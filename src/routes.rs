use axum::{
    extract::{State, Json},
    routing::{get, post},
    Router,
};
use diesel::prelude::*;
use serde_json::json;
use crate::{db::DbPool, models::*, schema::*};
use bcrypt::verify;
use serde::Deserialize;

pub fn api_routes() -> Router<DbPool> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/samples", get(get_samples).post(create_sample))
        .route("/samples/geojson", get(get_samples_geojson))
}

#[derive(Deserialize)]
pub struct AuthPayload {
    pub username: String,
    pub password: String,
}

async fn login(State(pool): State<DbPool>, Json(payload): Json<AuthPayload>) -> axum::response::Json<serde_json::Value> {
    let mut conn = pool.get().unwrap();
    let user = users::table
        .filter(users::username.eq(&payload.username))
        .first::<User>(&mut conn)
        .optional()
        .unwrap();

    if let Some(user) = user {
        if verify(&payload.password, &user.password_hash).unwrap_or(false) {
            return axum::response::Json(json!({ "token": "fake-jwt-token", "user": user }));
        }
    }
    axum::response::Json(json!({ "error": "Invalid credentials" }))
}

async fn get_samples(State(pool): State<DbPool>) -> axum::response::Json<Vec<SampleGeoJson>> {
    let mut conn = pool.get().unwrap();

    // Use raw sql to evaluate geometry as geojson
    let results = diesel::sql_query(
        "SELECT id, name, ST_AsGeoJSON(geom) as geom FROM samples LIMIT 100"
    )
    .load::<QuerySample>(&mut conn)
    .unwrap();

    let mapped = results.into_iter().map(|s| SampleGeoJson {
        id: s.id,
        name: s.name,
        geom: serde_json::from_str(&s.geom).unwrap_or(json!(null)),
    }).collect();

    axum::response::Json(mapped)
}

#[derive(QueryableByName)]
struct QuerySample {
    #[diesel(sql_type = diesel::sql_types::Integer)]
    id: i32,
    #[diesel(sql_type = diesel::sql_types::Text)]
    name: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    geom: String,
}

#[derive(Deserialize)]
pub struct CreateSample {
    pub name: String,
    pub lat: f64,
    pub lng: f64,
}

async fn create_sample(State(pool): State<DbPool>, Json(payload): Json<CreateSample>) -> axum::response::Json<serde_json::Value> {
    let mut conn = pool.get().unwrap();
    let _ = diesel::sql_query(
        "INSERT INTO samples (name, geom) VALUES ($1, ST_SetSRID(ST_MakePoint($2, $3), 4326))"
    )
    .bind::<diesel::sql_types::Text, _>(&payload.name)
    .bind::<diesel::sql_types::Double, _>(payload.lng)
    .bind::<diesel::sql_types::Double, _>(payload.lat)
    .execute(&mut conn);

    axum::response::Json(json!({ "success": true }))
}

async fn get_samples_geojson(State(pool): State<DbPool>) -> axum::response::Json<serde_json::Value> {
    let mut conn = pool.get().unwrap();

    let results = diesel::sql_query(
        "SELECT id, name, ST_AsGeoJSON(geom) as geom FROM samples"
    )
    .load::<QuerySample>(&mut conn)
    .unwrap();

    let features: Vec<serde_json::Value> = results.into_iter().map(|s| {
        json!({
            "type": "Feature",
            "id": s.id,
            "geometry": serde_json::from_str::<serde_json::Value>(&s.geom).unwrap_or(json!(null)),
            "properties": {
                "name": s.name
            }
        })
    }).collect();

    let feature_collection = json!({
        "type": "FeatureCollection",
        "features": features
    });

    axum::response::Json(feature_collection)
}
