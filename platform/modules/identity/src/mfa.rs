// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{contracts::DATABASE, user::User};
use laravel::{crypt, db};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use totp_rs::{Algorithm, Secret, TOTP};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub(crate) struct Challenge {
    user_id: u64,
    password_fingerprint: String,
    issued: i64,
    pub action: Action,
}

#[derive(Serialize, Deserialize)]
pub(crate) enum Action {
    Verify(Uuid),
    Enroll { key: String, codes: Vec<String> },
}

fn digest(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}

fn random<const N: usize>() -> laravel::Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| laravel::abort(503))?;
    Ok(bytes)
}

impl Challenge {
    pub fn issue(user: &User, factor: Option<Uuid>) -> laravel::Result<String> {
        let action = match factor {
            Some(id) => Action::Verify(id),
            None => {
                let key = Secret::Raw(random::<20>()?.to_vec()).to_encoded().to_string();
                let codes = (0..10)
                    .map(|_| random::<16>().map(hex::encode))
                    .collect::<laravel::Result<Vec<_>>>()?;
                Action::Enroll { key, codes }
            }
        };
        crypt::encrypt(Self {
            user_id: user.id,
            password_fingerprint: digest(user.password.as_str()),
            issued: laravel::now().timestamp().as_second(),
            action,
        })
    }

    pub async fn read(payload: &str) -> laravel::Result<(Self, User)> {
        let challenge: Self = crypt::decrypt(payload).map_err(|_| laravel::abort(401))?;
        let age = laravel::now().timestamp().as_second().saturating_sub(challenge.issued);
        if !(0..300).contains(&age) {
            return Err(laravel::abort(401));
        }
        let user = User::find(challenge.user_id)
            .await?
            .ok_or_else(|| laravel::abort(401))?;
        if digest(user.password.as_str()) != challenge.password_fingerprint {
            return Err(laravel::abort(401));
        }
        let expected = match challenge.action {
            Action::Enroll { .. } => None,
            Action::Verify(id) => Some(id),
        };
        if factor_id(user.id).await? != expected {
            return Err(laravel::abort(401));
        }
        Ok((challenge, user))
    }

    pub async fn confirm(&self, code: &str) -> laravel::Result<Option<Uuid>> {
        match &self.action {
            Action::Verify(id) => verify(self.user_id, *id, code).await,
            Action::Enroll { key, codes } => {
                let Some(step) = matched_step(key, code)? else {
                    return Ok(None);
                };
                enroll(self, key, codes, step).await
            }
        }
    }
}

pub(crate) async fn factor_id(user: u64) -> laravel::Result<Option<Uuid>> {
    let db = db::connection(DATABASE)?;
    db::query!(db, "SELECT id FROM identity_factors WHERE user_id={user}")
        .scalar::<Uuid>()
        .await
}

fn matched_step(key: &str, code: &str) -> laravel::Result<Option<i64>> {
    let bytes = Secret::Encoded(key.to_owned())
        .to_bytes()
        .map_err(|_| laravel::abort(503))?;
    let totp = TOTP::new(Algorithm::SHA1, 6, 0, 30, bytes).map_err(|_| laravel::abort(503))?;
    let step = laravel::now().timestamp().as_second() / 30;
    Ok([step, step - 1, step + 1]
        .into_iter()
        .find(|s| *s >= 0 && totp.check(code, (*s as u64) * 30)))
}

async fn enroll(challenge: &Challenge, key: &str, codes: &[String], step: i64) -> laravel::Result<Option<Uuid>> {
    let db = db::connection(DATABASE)?;
    let user = challenge.user_id;
    let factor = Uuid::now_v7();
    let secret = crypt::encrypt((user, factor, key))?;
    db.transaction(async |tx| {
        // Serialize credentials changes with activation, including changes after the HTTP check.
        let password = db::query!(tx, "SELECT password FROM users WHERE id={user} FOR UPDATE")
            .scalar::<String>()
            .await?;
        if !password.is_some_and(|hash| digest(&hash) == challenge.password_fingerprint) {
            return Ok(None);
        }
        // A second enrollment attempt must never overwrite an established factor.
        let inserted = db::query!(
            tx,
            "INSERT INTO identity_factors(user_id,id,encrypted_secret,last_step)
            SELECT {user},{factor},{secret},{step} FROM users WHERE id={user} AND NOT is_platform_operator
            AND NOT EXISTS (SELECT 1 FROM identity_memberships WHERE user_id={user} AND revoked_at IS NULL AND is_admin)
            ON CONFLICT (user_id) DO NOTHING RETURNING id"
        )
        .scalar::<Uuid>()
        .await?;
        if inserted.is_none() {
            return Ok(None);
        }
        for code in codes {
            let hash = digest(code);
            db::query!(
                tx,
                "INSERT INTO identity_recovery_codes(factor_id,digest) VALUES ({factor},{hash})"
            )
            .statement()
            .await?;
        }
        Ok(Some(factor))
    })
    .await
}

async fn verify(user: u64, factor: Uuid, code: &str) -> laravel::Result<Option<Uuid>> {
    let db = db::connection(DATABASE)?;
    let Some(payload) = db::query!(
        db,
        "SELECT encrypted_secret FROM identity_factors WHERE user_id={user} AND id={factor}"
    )
    .scalar::<String>()
    .await?
    else {
        return Ok(None);
    };
    let (owner, id, key): (u64, Uuid, String) = crypt::decrypt(&payload)?;
    if (owner, id) != (user, factor) {
        return Ok(None);
    }
    // Each conditional write is the single point of consumption, even across concurrent sessions.
    let consumed = if code.len() == 32 {
        let hash = digest(code);
        db::query!(
            db,
            "DELETE FROM identity_recovery_codes WHERE factor_id={factor} AND digest={hash}"
        )
        .delete()
        .await?
    } else {
        let Some(step) = matched_step(&key, code)? else {
            return Ok(None);
        };
        db::query!(
            db,
            "UPDATE identity_factors SET last_step={step}, lock_version=lock_version+1
            WHERE id={factor} AND user_id={user} AND last_step<{step}"
        )
        .update()
        .await?
    };
    Ok((consumed == 1).then_some(factor))
}
