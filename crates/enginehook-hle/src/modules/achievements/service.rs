//! The two requests of the achievements service the title makes, answered
//! from the store: the list of a player, and a report of progress. Every
//! other form is refused by name, with a status of its own.
//!
//! A refusal is never a 5xx: the services library then tries another way that
//! this host does not have.

use enginehook_mods::json::{self, Value};

use super::store::{Entries, Store, Unlock};
use crate::modules::xuser::XUID;

const HOST: &str = "https://achievements.xboxlive.com";
/// How the service writes "not unlocked".
const NEVER: &str = "0001-01-01T00:00:00.0000000Z";

/// A refusal: its HTTP status and its name in the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused(pub u32, pub &'static str);

pub const NOT_KEPT: Refused = Refused(403, "achievements-no-file-named");
pub const NOT_OPEN: Refused = Refused(403, "achievements-file-not-open");
pub const NOT_WRITTEN: Refused = Refused(403, "achievements-file-not-written");
pub const PATH: Refused = Refused(404, "achievements-request-path");
pub const METHOD: Refused = Refused(405, "achievements-request-method");
pub const PLAYER: Refused = Refused(403, "achievements-request-player");
pub const TITLE: Refused = Refused(403, "achievements-request-title");
pub const QUERY: Refused = Refused(400, "achievements-request-query");
pub const BODY: Refused = Refused(400, "achievements-request-body");
pub const NUMBER: Refused = Refused(400, "achievements-request-number");
pub const PERCENT: Refused = Refused(400, "achievements-request-percent");

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub body: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u32,
    pub body: String,
}

impl Answer {
    pub fn refused(why: Refused) -> Answer {
        Answer { status: why.0, body: "{}".to_owned() }
    }
}

/// What follows the service's host in `url`; `None`: it is of another host.
fn path_of(url: &str) -> Option<&str> {
    let (host, path) = url.split_at_checked(HOST.len())?;
    (host.eq_ignore_ascii_case(HOST) && path.starts_with('/')).then_some(path)
}

/// Whether the address is of the achievements service.
pub fn is_ours(url: &str) -> bool {
    path_of(url).is_some()
}

/// The answer, and the achievements it unlocked; `found` as in
/// [`Store::report`].
pub fn answer(store: &mut Store, request: &Request, found: impl Fn(u32) -> bool, now: u64) -> (Answer, Vec<Unlock>) {
    match answered(store, request, found, now) {
        Ok((body, unlocked)) => (Answer { status: 200, body }, unlocked),
        Err(why) => {
            tracing::warn!(refusal = why.1, status = why.0, method = %request.method, url = %request.url, "achievements: a request is refused");
            (Answer::refused(why), Vec::new())
        }
    }
}

fn answered(store: &mut Store, request: &Request, found: impl Fn(u32) -> bool, now: u64) -> Result<(String, Vec<Unlock>), Refused> {
    let path = path_of(&request.url).ok_or(PATH)?;
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let (player, rest) = path.strip_prefix("/users/xuid(").and_then(|p| p.split_once(")/achievements")).ok_or(PATH)?;
    if player.parse() != Ok(XUID) {
        return Err(PLAYER);
    }
    match (rest, request.method.as_str()) {
        ("", "GET") => Ok((list(store, query)?, Vec::new())),
        ("", _) => Err(METHOD),
        (rest, method) => {
            let config = rest.strip_prefix('/').and_then(|r| r.strip_suffix("/update")).filter(|c| !c.is_empty() && !c.contains('/')).ok_or(PATH)?;
            if method != "POST" {
                return Err(METHOD);
            }
            if !query.is_empty() {
                return Err(QUERY);
            }
            let reported = reported(store, config, &request.body)?;
            let unlocked = store.report(&reported, found, now).map_err(|e| {
                tracing::error!("achievements: {}: {e}", super::store::FILE);
                NOT_WRITTEN
            })?;
            for Unlock { id, found } in &unlocked {
                tracing::info!(id, found_in_the_save = found, "achievements: unlocked");
            }
            Ok(("{}".to_owned(), unlocked))
        }
    }
}

/// The percents of a report's body.
fn reported(store: &Store, config: &str, body: &[u8]) -> Result<Vec<(u32, u8)>, Refused> {
    let body = std::str::from_utf8(body).ok().and_then(|text| json::parse(text).ok()).ok_or(BODY)?;
    let text = |key| body.get(key).and_then(Value::as_str);
    if text("action") != Some("progressUpdate") || !text("serviceConfigId").is_some_and(|c| c.eq_ignore_ascii_case(config)) {
        return Err(BODY);
    }
    if text("userId").and_then(|id| id.parse().ok()) != Some(XUID) {
        return Err(PLAYER);
    }
    if body.get("titleId").and_then(whole) != Some(store.title()) {
        return Err(TITLE);
    }
    let items = body.get("achievements").and_then(Value::as_array).filter(|items| !items.is_empty()).ok_or(BODY)?;
    items
        .iter()
        .map(|item| {
            let id = item.get("id").and_then(Value::as_str).ok_or(BODY)?;
            let id = id.parse().ok().filter(|id| store.numbers().has(*id)).ok_or(NUMBER)?;
            let percent = item.get("percentComplete").and_then(whole).filter(|p| *p <= 100).ok_or(PERCENT)?;
            Ok((id, percent as u8))
        })
        .collect()
}

fn whole(value: &Value) -> Option<u32> {
    match value {
        Value::Number(n) if n.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(n) => Some(*n as u32),
        _ => None,
    }
}

/// What the player has done, by number. What has not begun is left out: the
/// title keeps at zero what the list does not name, and nothing is known here
/// of a name or a description.
fn list(store: &Store, query: &str) -> Result<String, Refused> {
    let (mut skip, mut most, mut unlocked_only, mut by_time, mut titled) = (0, usize::MAX, false, false, false);
    for (key, value) in query.split('&').filter_map(|pair| pair.split_once('=').or((!pair.is_empty()).then_some((pair, "")))) {
        let number = || value.parse::<usize>().map_err(|_| QUERY);
        match (key, value) {
            ("titleId", id) if id.parse() == Ok(store.title()) => titled = true,
            ("titleId", _) => return Err(TITLE),
            ("skipItems", _) => skip = number()?,
            ("maxItems", _) => most = number()?,
            ("unlockedOnly", "true") => unlocked_only = true,
            ("orderBy", "unlocktime") => by_time = true,
            // By a name nobody knows here: by number, as without it.
            ("orderBy", "title") => {}
            _ => return Err(QUERY),
        }
    }
    if !titled {
        return Err(TITLE);
    }
    let entries: &Entries = store.entries();
    let mut shown: Vec<_> = entries.iter().filter(|(_, p)| !unlocked_only || p.unlocked.is_some()).collect();
    if by_time {
        shown.sort_by_key(|(_, p)| std::cmp::Reverse(p.unlocked));
    }
    let total = shown.len();
    let items: Vec<String> = shown.into_iter().skip(skip).take(most).map(|(id, p)| item(*id, p.percent, p.unlocked)).collect();
    if skip.saturating_add(items.len()) < total {
        // A page more would need its token: the title asks for all at once.
        return Err(QUERY);
    }
    Ok(format!(r#"{{"achievements":[{}],"pagingInfo":{{"continuationToken":null,"totalRecords":{total}}}}}"#, items.join(",")))
}

/// One achievement with every field the title's reader insists on; what is not
/// known is empty.
fn item(id: u32, percent: u8, unlocked: Option<u64>) -> String {
    let (state, when) = match unlocked {
        Some(when) => ("Achieved", iso(when)),
        None => ("InProgress", NEVER.to_owned()),
    };
    format!(
        concat!(
            r#"{{"id":"{id}","serviceConfigId":"","name":"","titleAssociations":[],"progressState":"{state}","#,
            r#""progression":{{"requirements":[{{"id":"","current":"{percent}","target":"100"}}],"timeUnlocked":"{when}"}},"#,
            r#""mediaAssets":[],"platforms":[],"isSecret":false,"description":"","lockedDescription":"","productId":"","#,
            r#""achievementType":"Persistent","participationType":"Individual","timeWindow":null,"rewards":[],"#,
            r#""estimatedTime":"00:00:00","deeplink":"","isRevoked":false}}"#
        ),
        id = id,
        state = state,
        percent = percent,
        when = when,
    )
}

fn iso(unix: u64) -> String {
    let s = enginehook_saves::copies::stamp(unix);
    format!("{}-{}-{}T{}:{}:{}.0000000Z", &s[..4], &s[4..6], &s[6..8], &s[9..11], &s[11..13], &s[13..15])
}
