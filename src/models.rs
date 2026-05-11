use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize)]
#[diesel(table_name = crate::schema::users)]
pub struct User {
    pub id: i32,
    pub username: String,
    #[serde(skip)]
    pub password_hash: String,
    pub created_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::users)]
pub struct NewUser<'a> {
    pub username: &'a str,
    pub password_hash: &'a str,
}

#[derive(Queryable, Selectable, Serialize, Deserialize)]
#[diesel(table_name = crate::schema::samples)]
pub struct Sample {
    pub id: i32,
    pub name: String,
    // We will handle geom manually via custom query or byte mapping
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize)]
pub struct SampleGeoJson {
    pub id: i32,
    pub name: String,
    pub geom: serde_json::Value,
}
