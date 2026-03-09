use rocket::serde::json::Json;
use diesel::prelude::*;
use crate::{DbConn, models::{Activity, User, ReportEntry}, schema::{activities, users}};

#[get("/report")]
pub async fn get_report(conn: DbConn) -> Json<Vec<ReportEntry>> {
    conn.run(|c| {
        let results = activities::table
            .left_join(users::table.on(activities::user_id.eq(users::id.nullable())))
            .order(activities::timestamp.desc()) // order by latest first might be good, but let's just stick to map
            .load::<(Activity, Option<User>)>(c)
            .expect("Error loading report");
            
        results.into_iter().map(|(act, user_opt)| {
            ReportEntry {
                id: act.id,
                user_id: act.user_id,
                user_name: user_opt.map(|u| u.username),
                action: act.action,
                timestamp: act.timestamp,
            }
        }).collect::<Vec<ReportEntry>>()
    }).await.into()
}