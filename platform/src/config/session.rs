// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::config::{
    self, Env,
    session::{Driver, Session},
};
use laravel::time::ToSpan;

#[config::section]
fn session(env: &Env) -> Session {
    let mut session = Session::from_env(env);
    let environment = env.get::<String>("APP_ENV").unwrap_or_default();
    let secure = !matches!(environment.as_str(), "local" | "testing");
    if !matches!(session.driver, Driver::Redis) && !(environment == "testing" && session.driver == Driver::Memory) {
        session.driver = Driver::Database;
        session.connection = Some("landlord".into());
    }
    if env.get::<u64>("SESSION_LIFETIME").is_none() {
        session.lifetime = 30.minutes().into();
    }
    session.domain = None;
    session.path = "/".into();
    session.http_only = true;
    session.same_site = Session::default().same_site;
    session.encrypt = true;
    if secure {
        session.secure = Some(true);
        session.cookie = "__Host-erp_session".into();
    }
    session
}
