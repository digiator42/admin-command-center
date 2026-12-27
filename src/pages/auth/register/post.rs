use gritton::http::response::HttpStatus;
use gritton::prelude::*;
use gritton::register_page;
use sea_orm::{ActiveModelTrait, Set};

use crate::models::system_users;
use crate::security::crypto::generate_hash;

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
    let role = form
        .fields
        .get("role")
        .and_then(|v| v.first())
        .map(|s| s.as_str().trim())
        .unwrap_or("Auditor");

    if username.is_empty() || password.is_empty() {
        return Response::new(
            HttpStatus::BadRequest.code(),
            Sanitizer::trust("Missing required creation credentials"),
        );
    }

    let hashed = match generate_hash(password) {
        Ok(h) => h,
        Err(_) => {
            return Response::new(
                HttpStatus::InternalServerError.code(),
                Sanitizer::trust("Internal crypto fault"),
            )
        }
    };

    let new_user = system_users::ActiveModel {
        id: sea_orm::ActiveValue::NotSet,
        username: Set(username.to_string()),
        password_hash: Set(hashed),
        role: Set(role.to_string()),
        created_at: Set(None),
    };

    match new_user.insert(db.as_ref()).await {
        Ok(_) => Response::redirect(HttpStatus::SeeOther.code(), "/login"),
        Err(err) => Response::new(
            HttpStatus::BadRequest.code(),
            Sanitizer::trust(&format!("Account deployment rejected: User might already exist ({err})")),
        ),
    }
}

register_page!(HttpMethod::POST, post_handler);
