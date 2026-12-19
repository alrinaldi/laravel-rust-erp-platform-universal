// SPDX-License-Identifier: AGPL-3.0-or-later
mod app;
pub mod config;
mod console;
pub mod events;
pub mod http;
pub mod listeners;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
mod documents;
mod items;
pub mod numbering;
mod partners;
