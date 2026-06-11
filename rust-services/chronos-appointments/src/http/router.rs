use axum::{
    routing::{delete, get, patch, post},
    Router,
};

use crate::http::handlers::{admin, appointments, participation};
use crate::AppState;

pub fn build(state: AppState) -> Router {
    let appointment_routes = Router::new()
        .route("/api/v2/appointments", get(appointments::search_appointments))
        .route("/api/v2/appointments", post(appointments::create_appointment))
        .route("/api/v2/appointments/:id", get(appointments::get_appointment))
        .route("/api/v2/appointments/:id", patch(appointments::update_appointment))
        .route("/api/v2/appointments/:id", delete(appointments::delete_appointment))
        .route("/api/v2/appointments/:id/cancel", post(appointments::cancel_appointment));

    let participation_routes = Router::new()
        .route(
            "/api/v2/appointments/:id/participants",
            get(participation::list_participants),
        )
        .route(
            "/api/v2/appointments/:id/participants/status",
            get(participation::get_status),
        )
        .route(
            "/api/v2/appointments/:id/participants/approve",
            post(participation::approve),
        )
        .route(
            "/api/v2/appointments/:id/participants/reject",
            post(participation::reject),
        )
        .route(
            "/api/v2/appointments/:id/participants/users",
            post(participation::add_user),
        )
        .route(
            "/api/v2/appointments/:id/participants/groups",
            post(participation::add_group),
        )
        .route(
            "/api/v2/appointments/:id/participants/users/:user_id",
            patch(participation::change_role),
        )
        .route(
            "/api/v2/appointments/:id/participants/users/:user_id",
            delete(participation::remove_user),
        )
        .route(
            "/api/v2/appointments/:id/participants/groups/:group_id",
            delete(participation::remove_group),
        );

    let admin_routes = Router::new()
        .route(
            "/api/v2/admin/appointments",
            post(admin::admin_create_appointment),
        )
        .route(
            "/api/v2/admin/appointments/:id/participants/groups",
            post(admin::admin_add_group),
        )
        .route(
            "/api/v2/admin/appointments/participants/status",
            post(admin::admin_change_participation_status),
        )
        .route(
            "/api/v2/admin/appointments/message",
            post(admin::admin_send_message),
        );

    Router::new()
        .merge(appointment_routes)
        .merge(participation_routes)
        .merge(admin_routes)
        .with_state(state)
}
