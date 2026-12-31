use super::service::Request;
use crate::modules::xuser::XUID;

#[cfg(windows)]
mod library;
mod service;
mod store;

const TITLE: u32 = 0x0123_ABCD;
const NUMBERS: super::store::Numbers = super::store::Numbers { count: 54, last: 1000 };
const NOW: u64 = 1_798_639_680;
const CONFIG: &str = "00000000-0000-0000-0000-000000000001";

fn list(query: &str) -> Request {
    Request { method: "GET".into(), url: format!("https://achievements.xboxlive.com/users/xuid({XUID})/achievements?{query}"), body: Vec::new() }
}

/// A report as the services library writes it.
fn report(items: &str) -> Request {
    Request {
        method: "POST".into(),
        url: format!("https://achievements.xboxlive.com/users/xuid({XUID})/achievements/{CONFIG}/update"),
        body: format!(r#"{{"action":"progressUpdate","serviceConfigId":"{CONFIG}","titleId":{TITLE},"userId":"{XUID}","achievements":[{items}]}}"#).into_bytes(),
    }
}

fn one(id: &str, percent: &str) -> Request {
    report(&format!(r#"{{"id":"{id}","percentComplete":{percent}}}"#))
}
