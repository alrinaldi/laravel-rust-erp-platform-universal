// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::documents::Access;
use erp_authorization::contracts::Actor;
use erp_documents::contracts::{self as docs, Clamd, ScannedFile};
use erp_identity::contracts::{User, authorize_workspace};
use laravel::{
    auth::Auth,
    http::{Download, UploadedFile},
    prelude::*,
    rate_limit::{self, Limit},
    validation::ValidRequest,
};
use uuid::Uuid;

pub(super) async fn access(auth: Auth<User>, session: &Session, request: &Request) -> laravel::Result<Access> {
    let workspace = authorize_workspace(auth, session, request).await?;
    let company = session
        .get::<Uuid>("selected_company")
        .ok_or_else(|| laravel::abort(403))?;
    Access::authorize(
        company,
        Actor {
            user: workspace.user_id,
            verified: workspace.verified,
        },
    )
    .await
}

#[laravel::input]
#[validate(authenticated)]
pub struct Upload {
    #[validate(required, max_length(36))]
    company: String,
    #[validate(required, max_length(36))]
    key: String,
    #[validate(required, max_kilobytes(5120))]
    file: UploadedFile,
}

pub async fn store(auth: Auth<User>, session: Session, input: ValidRequest<Upload>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    let scope = access(auth, &session, &request).await?;
    if scope.company().to_string() != form.company {
        return Err(laravel::abort(403));
    }
    rate_limit::attempt(&format!("documents:upload:{}", scope.user()), Limit::per_minute(30)).await??;
    let key = Uuid::parse_str(&form.key).map_err(|_| laravel::abort(422))?;
    if key.is_nil() {
        return Err(laravel::abort(422));
    }
    let config = laravel::config();
    let socket = config
        .section::<crate::config::services::Documents>()
        .clamd_socket
        .as_deref()
        .ok_or_else(|| laravel::abort(503))?;
    let file = ScannedFile::check(
        form.file.client_name().to_owned(),
        form.file.bytes().await?,
        &Clamd(socket),
    )
    .await?;
    let id = scope.store(file, key).await?;
    Ok(Json(serde_json::json!({"id":id})).with_header("cache-control", "no-store"))
}

#[laravel::query]
struct PageQuery {
    before: Option<String>,
}
pub async fn index(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Response> {
    let scope = access(auth, &session, &request).await?;
    let query = request.query::<PageQuery>().await?;
    let before = query
        .before
        .map(|s| s.parse())
        .transpose()
        .map_err(|_| laravel::abort(422))?;
    Ok(Json(docs::list(scope.company(), before).await?).with_header("cache-control", "no-store"))
}
#[laravel::query]
struct DownloadQuery {
    id: String,
}
pub async fn download(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Response> {
    let scope = access(auth, &session, &request).await?;
    let query = request.query::<DownloadQuery>().await?;
    let id = query.id.parse().map_err(|_| laravel::abort(422))?;
    let (name, bytes) = scope.download(id).await?;
    Ok(Download::new(name, bytes).into_response().with_headers([
        ("cache-control", "private, no-store"),
        ("content-type", "application/octet-stream"),
        ("x-content-type-options", "nosniff"),
        ("content-security-policy", "default-src 'none'; sandbox"),
    ]))
}
