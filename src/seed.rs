use crate::{db::DbPool, schema::users};
use diesel::prelude::*;
use bcrypt::{hash, DEFAULT_COST};

pub fn seed_db(pool: &DbPool) {
    let mut conn = pool.get().unwrap();

    let count: i64 = users::table.count().get_result(&mut conn).unwrap();
    if count == 0 {
        let hp = hash("password", DEFAULT_COST).unwrap();
        diesel::insert_into(users::table)
            .values((
                users::username.eq("admin"),
                users::password_hash.eq(hp),
            ))
            .execute(&mut conn)
            .unwrap();

        diesel::sql_query(
            "INSERT INTO samples (name, geom) VALUES ('Sample 1', ST_SetSRID(ST_MakePoint(1.0, 1.0), 4326))"
        ).execute(&mut conn).unwrap();
        
        println!("Database seeded.");
    }
}

pub fn seed_samples(pool: &DbPool, count: i32) {
    let mut conn = pool.get().unwrap();
    for i in 0..count {
        let lat = ((i as f64 * 13.7) % 180.0) - 90.0;
        let lng = ((i as f64 * 47.9) % 360.0) - 180.0;
        let name = format!("Generated Sample {}", i);
        let _ = diesel::sql_query(
            "INSERT INTO samples (name, geom) VALUES ($1, ST_SetSRID(ST_MakePoint($2, $3), 4326))"
        )
        .bind::<diesel::sql_types::Text, _>(&name)
        .bind::<diesel::sql_types::Double, _>(lng)
        .bind::<diesel::sql_types::Double, _>(lat)
        .execute(&mut conn);
    }
    println!("Created {} samples.", count);
}
