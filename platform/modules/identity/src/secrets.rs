// SPDX-License-Identifier: AGPL-3.0-or-later
use sha2::{Digest, Sha256};
pub(crate) fn digest(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}
pub(crate) fn random<const N: usize>() -> laravel::Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| laravel::abort(503))?;
    Ok(bytes)
}
