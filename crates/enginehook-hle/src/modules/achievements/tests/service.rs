use enginehook_mods::json::{self, Value};

use super::super::service::{self, Answer, Refused, Request, is_ours};
use super::super::store::{FILE, Store};
use super::{CONFIG, NUMBERS, NOW, TITLE, list, one, report};
use crate::modules::xuser::XUID;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join(FILE), TITLE, NUMBERS, NOW).unwrap();
    (dir, store)
}

/// The answer in a game that goes on, and the numbers unlocked.
fn answer(store: &mut Store, request: &Request, now: u64) -> (Answer, Vec<u32>) {
    let (said, unlocked) = service::answer(store, request, |_| false, now);
    (said, unlocked.into_iter().map(|u| u.id).collect())
}

fn items(answer: &Answer) -> Vec<Value> {
    assert_eq!(answer.status, 200, "{answer:?}");
    json::parse(&answer.body).unwrap().get("achievements").unwrap().as_array().unwrap().to_vec()
}

fn text<'a>(item: &'a Value, path: &[&str]) -> &'a str {
    path.iter().fold(item, |v, key| v.get(key).unwrap()).as_str().unwrap()
}

/// The query of the title's one request.
fn all() -> Request {
    list(&format!("titleId={TITLE}&maxItems=55"))
}

#[test]
fn an_unlock_is_answered_once_and_listed_from_then_on() {
    let (_dir, mut store) = store();
    assert!(items(&answer(&mut store, &all(), NOW).0).is_empty());
    let (said, unlocked) = answer(&mut store, &one("7", "100"), NOW);
    assert_eq!((said.status, unlocked), (200, vec![7]));
    let (said, unlocked) = answer(&mut store, &one("7", "100"), NOW + 9);
    assert_eq!((said.status, unlocked), (200, vec![]), "the title may report it again");
    answer(&mut store, &one("12", "40"), NOW);
    let listed = items(&answer(&mut store, &all(), NOW).0);
    assert_eq!(listed.len(), 2);
    assert_eq!((text(&listed[0], &["id"]), text(&listed[0], &["progressState"])), ("7", "Achieved"));
    assert_eq!(text(&listed[0], &["progression", "timeUnlocked"]), "2026-12-30T14:08:00.0000000Z");
    assert_eq!((text(&listed[1], &["id"]), text(&listed[1], &["progressState"])), ("12", "InProgress"));
    let needs = listed[1].get("progression").unwrap().get("requirements").unwrap().as_array().unwrap();
    assert_eq!((text(&needs[0], &["current"]), text(&needs[0], &["target"])), ("40", "100"));
}

/// The title's reader gives the whole list up when one of these is missing or
/// of another kind.
#[test]
fn an_item_has_every_field_the_title_insists_on() {
    let (_dir, mut store) = store();
    answer(&mut store, &report(r#"{"id":"1","percentComplete":100},{"id":"2","percentComplete":5}"#), NOW);
    let said = answer(&mut store, &all(), NOW).0;
    let paging = json::parse(&said.body).unwrap().get("pagingInfo").cloned().unwrap();
    assert_eq!(paging.get("continuationToken"), Some(&Value::Null));
    for item in items(&said) {
        for key in ["id", "serviceConfigId", "name", "progressState", "description", "lockedDescription", "productId", "achievementType", "participationType", "estimatedTime", "deeplink"] {
            assert!(item.get(key).unwrap().as_str().is_some(), "{key}");
        }
        for key in ["titleAssociations", "mediaAssets", "platforms", "rewards"] {
            assert!(item.get(key).unwrap().as_array().is_some(), "{key}");
        }
        assert_eq!(item.get("isRevoked").unwrap().as_bool(), Some(false));
        assert_eq!(item.get("timeWindow"), Some(&Value::Null));
        assert_eq!(text(&item, &["progression", "timeUnlocked"]).len(), 28);
    }
}

#[test]
fn the_list_follows_its_query() {
    let (_dir, mut store) = store();
    answer(&mut store, &report(r#"{"id":"1","percentComplete":5}"#), NOW);
    answer(&mut store, &one("2", "100"), NOW);
    answer(&mut store, &one("3", "100"), NOW + 5);
    let mut ids = |query: &str| {
        let said = answer(&mut store, &list(&format!("titleId={TITLE}{query}")), NOW).0;
        items(&said).iter().map(|i| text(i, &["id"]).to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(ids(""), ["1", "2", "3"]);
    assert_eq!(ids("&unlockedOnly=true&maxItems=2"), ["2", "3"]);
    assert_eq!(ids("&orderBy=unlocktime"), ["3", "2", "1"]);
    assert_eq!(ids("&skipItems=2"), ["3"]);
    let first_page = answer(&mut store, &list(&format!("titleId={TITLE}&maxItems=1")), NOW).0;
    assert_eq!(first_page.status, service::QUERY.0, "a list cut short is never passed off as whole");
}

#[test]
fn unknown_forms_are_refused_and_change_nothing() {
    let (_dir, mut store) = store();
    let edit = |request: Request, from: &str, to: &str| {
        let body = String::from_utf8(request.body).unwrap();
        assert!(request.url.contains(from) || body.contains(from), "{from}");
        Request { url: request.url.replace(from, to), body: body.replace(from, to).into_bytes(), ..request }
    };
    let player = XUID.to_string();
    let cases: Vec<(Request, Refused)> = vec![
        (one("0", "100"), service::NUMBER),
        (one("55", "100"), service::NUMBER),
        (one("999", "100"), service::NUMBER),
        (one("1001", "100"), service::NUMBER),
        (one("-1", "100"), service::NUMBER),
        (one("seven", "100"), service::NUMBER),
        (report(r#"{"id":"1","percentComplete":100},{"id":"99","percentComplete":100}"#), service::NUMBER),
        (one("7", "101"), service::PERCENT),
        (one("7", "-1"), service::PERCENT),
        (one("7", "1.5"), service::PERCENT),
        (one("7", "\"100\""), service::PERCENT),
        (report(""), service::BODY),
        (report(r#"{"percentComplete":100}"#), service::BODY),
        (edit(one("7", "100"), "progressUpdate", "reset"), service::BODY),
        (edit(one("7", "100"), "{\"action", "\"action"), service::BODY),
        (Request { body: vec![0xff, 0xfe], ..one("7", "100") }, service::BODY),
        (edit(one("7", "100"), &format!("Id\":\"{CONFIG}"), "Id\":\"other"), service::BODY),
        (edit(one("7", "100"), &TITLE.to_string(), "5"), service::TITLE),
        (edit(one("7", "100"), &player, "5"), service::PLAYER),
        (Request { method: "PUT".into(), ..one("7", "100") }, service::METHOD),
        (Request { method: "DELETE".into(), ..all() }, service::METHOD),
        (edit(one("7", "100"), "/update", "/reset"), service::PATH),
        (edit(all(), "/users/", "/groups/"), service::PATH),
        (edit(all(), &player, "5"), service::PLAYER),
        (list("titleId=5"), service::TITLE),
        (list("maxItems=5"), service::TITLE),
        (list(&format!("titleId={TITLE}&types=Challenge")), service::QUERY),
        (list(&format!("titleId={TITLE}&maxItems=many")), service::QUERY),
        (list(&format!("titleId={TITLE}&continuationToken=1")), service::QUERY),
    ];
    for (request, why) in cases {
        let (said, unlocked) = answer(&mut store, &request, NOW);
        assert_eq!((said, unlocked), (Answer::refused(why), vec![]), "{} {} {}", why.1, request.url, String::from_utf8_lossy(&request.body));
        assert!((400..500).contains(&why.0));
    }
    assert!(store.entries().is_empty());
}

#[test]
fn only_the_achievements_service_is_ours() {
    assert!(is_ours(&all().url) && is_ours("HTTPS://Achievements.XboxLive.com/users"));
    for other in ["", "https://achievements.xboxlive.com", "https://achievements.xboxlive.com.example/users", "https://example.invalid/achievements.xboxlive.com/", "http://achievements.xboxlive.com/users", "https://achievements.xboxlive.co\u{e9}/"] {
        assert!(!is_ours(other), "{other}");
    }
}

#[test]
fn the_one_for_all_the_others_is_kept_and_listed() {
    let (_dir, mut store) = store();
    answer(&mut store, &one("54", "100"), NOW);
    let (said, unlocked) = answer(&mut store, &one("1000", "100"), NOW);
    assert_eq!((said.status, unlocked), (200, vec![1000]));
    let listed = items(&answer(&mut store, &all(), NOW).0);
    assert_eq!(listed.iter().map(|i| text(i, &["id"])).collect::<Vec<_>>(), ["54", "1000"]);
}

#[test]
fn an_unlock_says_whether_the_save_had_it() {
    let (_dir, mut store) = store();
    let both = report(r#"{"id":"1","percentComplete":100},{"id":"2","percentComplete":100}"#);
    let unlocked = service::answer(&mut store, &both, |id| id == 1, NOW).1;
    assert_eq!(unlocked.iter().map(|u| (u.id, u.found)).collect::<Vec<_>>(), [(1, true), (2, false)]);
}
