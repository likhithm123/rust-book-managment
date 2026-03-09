use rocket::serde::json::Json;
use diesel::prelude::*;
use crate::{DbConn, models::*, schema::books};

#[post("/books", data = "<book>")]
pub async fn add_book(conn: DbConn, book: Json<NewBook>) -> String {
    conn.run(move |c| {
        diesel::insert_into(books::table)
            .values(&book.into_inner())
            .execute(c)
            .expect("Insert failed");
    }).await;

    "Book Added".into()
}

#[get("/books")]
pub async fn get_books(conn: DbConn) -> Json<Vec<Book>> {
    conn.run(|c| {
        books::table
            .load::<Book>(c)
            .expect("Error loading books")
    }).await.into()
}

#[get("/books/search?<q>")]
pub async fn search_books(conn: DbConn, q: String) -> Json<Vec<Book>> {
    conn.run(move |c| {
        let pattern = format!("%{}%", q);
        books::table
            .filter(books::title.ilike(pattern.clone()).or(books::author.ilike(pattern)))
            .load::<Book>(c)
            .expect("Error searching books")
    }).await.into()
}

#[put("/books/<id>", data = "<book>")]
pub async fn update_book(conn: DbConn, id: i32, book: Json<NewBook>) -> String {
    conn.run(move |c| {
        diesel::update(books::table.find(id))
            .set((
                books::title.eq(&book.title),
                books::author.eq(&book.author),
                books::price.eq(book.price),
                books::quantity.eq(book.quantity),
            ))
            .execute(c)
            .expect("Update failed");
    }).await;

    "Updated".into()
}

#[delete("/books/<id>")]
pub async fn delete_book(conn: DbConn, id: i32) -> Result<String, String> {
    let result = conn.run(move |c| {
        diesel::delete(books::table.find(id))
            .execute(c)
    }).await;

    match result {
        Ok(_) => Ok("Deleted".into()),
        Err(e) => Err(format!("Delete failed: {}", e))
    }
}