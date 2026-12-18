// SPDX-License-Identifier: AGPL-3.0-or-later
use laravel::config::{self, Env, hashing::Hashing};

#[config::section]
fn hashing(env: &Env) -> Hashing {
    let mut settings = Hashing::from_env(env);
    if env.get::<String>("APP_ENV").as_deref() != Some("testing") {
        settings.rounds = settings.rounds.max(12);
    }
    settings
}
