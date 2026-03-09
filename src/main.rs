#[macro_use] extern crate rocket;

mod schema;
mod models;
mod db;
mod routes;

use db::DbConn;
use rocket_cors::{AllowedOrigins, CorsOptions};

#[launch]
fn rocket() -> _ {
    let cors = CorsOptions {
        allowed_origins: AllowedOrigins::all(),
        allowed_methods: vec![
            rocket::http::Method::Get,
            rocket::http::Method::Post,
            rocket::http::Method::Put,
            rocket::http::Method::Delete,
            rocket::http::Method::Options,
        ].into_iter().map(From::from).collect(),
        allow_credentials: true,
        ..Default::default()
    }
    .to_cors()
    .expect("Error while building CORS");

    rocket::build()
        .attach(DbConn::fairing())
        .attach(cors)
        .mount("/", routes![
            routes::books::add_book,
            routes::books::get_books,
            routes::books::update_book,
            routes::books::delete_book,
            routes::books::search_books,
            routes::users::login,
            routes::users::register,
            routes::report::get_report
        ])
}