CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR NOT NULL UNIQUE,
    password_hash VARCHAR NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE samples (
    id SERIAL PRIMARY KEY,
    name VARCHAR NOT NULL,
    geom geometry(Point, 4326) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
