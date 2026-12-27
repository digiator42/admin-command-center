use gritton::http::response::HttpStatus;
use gritton::prelude::*;
use gritton::register_page;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::models::system_users;
use crate::security::crypto::verify_password;

pub async fn post_handler(ctx: RequestContext) -> Response {
    let Some(ref db) = ctx.db else {
        return Response::new(
            HttpStatus::InternalServerError.code(),
            Sanitizer::trust("Database context pool missing"),
        );
    };

    let form = ctx.req.parse_form_body();
    let username = form
        .fields
        .get("username")
        .and_then(|v| v.first())
        .map(|s| s.as_str().trim())
        .unwrap_or("");
    let password = form
        .fields
        .get("password")
        .and_then(|v| v.first())
        .map(|s| s.as_str().trim())
        .unwrap_or("");

    if let Ok(Some(user)) = system_users::Entity::find()
        .filter(system_users::Column::Username.eq(username))
        .one(db.as_ref())
        .await
    {
        if verify_password(password, user.password_hash.trim()) {
            if let Some(ref session) = ctx.session {
                let mut session = session.lock().unwrap();
                session.data.insert("user_id".into(), user.id.to_string());
                session.data.insert("role".into(), user.role.to_string());
            }
            return Response::redirect(HttpStatus::SeeOther.code(), "/dashboard");
        }
    }

    Response::redirect(HttpStatus::SeeOther.code(), "/auth/login?error=Unauthorized")
}

register_page!(HttpMethod::POST, post_handler);
