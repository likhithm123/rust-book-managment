use diesel::prelude::*;
use serde::{Serialize, Deserialize};
use crate::schema::{books, users, activities};

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = books)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Book {
    pub id: i32,
    pub title: String,
    pub author: String,
    pub price: f64,
    pub quantity: i32,
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = books)]
pub struct NewBook {
    pub title: String,
    pub author: String,
    pub price: f64,
    pub quantity: i32,
}

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: i32,
    pub username: String,
    pub password: String,
    pub logged_in: Option<bool>,
}

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = activities)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Activity {
    pub id: i32,
    pub user_id: Option<i32>,
    pub action: String,
    pub timestamp: Option<chrono::NaiveDateTime>,
}

#[derive(Serialize)]
pub struct ReportEntry {
    pub id: i32,
    pub user_id: Option<i32>,
    pub user_name: Option<String>,
    pub action: String,
    pub timestamp: Option<chrono::NaiveDateTime>,
}