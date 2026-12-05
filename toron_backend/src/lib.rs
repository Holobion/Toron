//! Toron backend: write API, and later authentication, in front of PostgreSQL.

pub mod config;
pub mod domain;
pub mod error;
pub mod healthcheck;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod telemetry;
