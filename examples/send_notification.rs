//! Sends a push notification to all the subscribers of a project
//! (or to some users, if you pass their user IDs).
//!
//! ```sh
//! export PUSHPAD_AUTH_TOKEN=token
//! export PUSHPAD_PROJECT_ID=123
//! cargo run --example send_notification -- "Hello world!" user1 user2
//! ```

use std::env;
use std::error::Error;

use pushpad::{Client, NotificationCreateParams};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let auth_token = env::var("PUSHPAD_AUTH_TOKEN").map_err(|_| "set PUSHPAD_AUTH_TOKEN")?;
    let project_id = env::var("PUSHPAD_PROJECT_ID")
        .map_err(|_| "set PUSHPAD_PROJECT_ID")?
        .parse()?;

    let mut args = env::args().skip(1);
    let body = args.next().unwrap_or_else(|| "Hello world!".to_owned());
    let uids: Vec<String> = args.collect();

    let client = Client::builder(auth_token).project_id(project_id).build()?;

    let mut params = NotificationCreateParams::new().body(body);
    if !uids.is_empty() {
        params = params.uids(uids);
    }

    let res = client.notifications().create(&params).await?;

    println!("Notification ID: {}", res.id);
    println!("Devices: {}", res.scheduled.unwrap_or_default());
    if let Some(uids) = res.uids {
        println!("Subscribed users: {}", uids.join(", "));
    }

    Ok(())
}
