// @generated automatically by Diesel CLI.

diesel::table! {
    activities (id) {
        id -> Int4,
        user_id -> Nullable<Int4>,
        action -> Varchar,
        timestamp -> Nullable<Timestamp>,
    }
}

diesel::table! {
    books (id) {
        id -> Int4,
        title -> Varchar,
        author -> Varchar,
        price -> Float8,
        quantity -> Int4,
    }
}

diesel::table! {
    users (id) {
        id -> Int4,
        username -> Varchar,
        password -> Varchar,
        logged_in -> Nullable<Bool>,
    }
}

diesel::joinable!(activities -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(activities, books, users,);
