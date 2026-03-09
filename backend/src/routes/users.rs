use diesel::prelude::*;
use crate::{DbConn, models::User, schema::{users, activities}};

#[post("/register/<username>/<password>")]
pub async fn register(conn: DbConn, username: String, password: String) -> String {
    let username_clone = username.clone();
    let password_clone = password.clone();
    
    let result = conn.run(move |c| {
        // Check if user exists
        let exists = users::table
            .filter(users::username.eq(&username_clone))
            .first::<User>(c)
            .is_ok();
            
        if exists {
            return "User already exists".to_string();
        }

        diesel::insert_into(users::table)
            .values((
                users::username.eq(&username_clone),
                users::password.eq(&password_clone),
                users::logged_in.eq(true)
            ))
            .execute(c)
            .expect("Failed to create user");

        // Log registration activity
        diesel::insert_into(activities::table)
            .values((
                activities::action.eq(format!("Account Created: {}", username_clone)),
            ))
            .execute(c)
            .ok();

        "Success".to_string()
    }).await;
    
    result
}

#[post("/login/<username>/<password>")]
pub async fn login(conn: DbConn, username: String, password: String) -> String {
    let is_activity = password.contains("[");
    let username_clone = username.clone();
    let password_clone = password.clone();

    let result = conn.run(move |c| {
        let user_result = users::table
            .filter(users::username.eq(&username_clone))
            .first::<User>(c);

        match user_result {
            Ok(u) => {
                // If it's a real login attempt (not activity record), check password
                if !is_activity {
                    if u.password != password_clone {
                        return "Invalid Password".to_string();
                    }
                    
                    diesel::update(users::table.find(u.id))
                        .set(users::logged_in.eq(true))
                        .execute(c)
                        .ok();
                }
                
                // Record activity if applicable
                if is_activity {
                    diesel::insert_into(activities::table)
                        .values((
                            activities::user_id.eq(u.id),
                            activities::action.eq(password_clone),
                        ))
                        .execute(c)
                        .ok();
                } else {
                    diesel::insert_into(activities::table)
                        .values((
                            activities::user_id.eq(u.id),
                            activities::action.eq("Logged In".to_string()),
                        ))
                        .execute(c)
                        .ok();
                }
                
                "Success".to_string()
            },
            Err(_) => {
                if is_activity {
                    // Log activity for system/guest if user not found
                    diesel::insert_into(activities::table)
                        .values((
                            activities::action.eq(format!("Guest Action: {} -> {}", username_clone, password_clone)),
                        ))
                        .execute(c)
                        .ok();
                    "Success".to_string()
                } else {
                    "User not found".to_string()
                }
            }
        }
    }).await;

    result
}
