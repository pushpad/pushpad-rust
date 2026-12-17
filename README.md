# Pushpad - Web Push Notifications

[![Crates.io](https://img.shields.io/crates/v/pushpad.svg)](https://crates.io/crates/pushpad)
[![Docs.rs](https://docs.rs/pushpad/badge.svg)](https://docs.rs/pushpad)
![Build Status](https://github.com/pushpad/pushpad-rust/workflows/CI/badge.svg)
 
[Pushpad](https://pushpad.xyz) is a service for sending push notifications from websites and web apps. It uses the **Push API**, which is a standard supported by all major browsers (Chrome, Firefox, Opera, Edge, Safari).

The notifications are delivered in real time even when the users are not on your website and you can target specific users or send bulk notifications.

## Installation

You can add the crate to your project:

```bash
cargo add pushpad
```

The library is async, so you also need an async runtime like [Tokio](https://tokio.rs):

```bash
cargo add tokio --features macros,rt-multi-thread
```

Then import the types:

```rust
use pushpad::{
    Client, NotificationAction, NotificationCreateParams, NotificationListParams,
    ProjectCreateParams, ProjectUpdateParams, SenderCreateParams, SenderUpdateParams,
    SubscriptionCountParams, SubscriptionCreateParams, SubscriptionListParams,
    SubscriptionUpdateParams,
};
```

## Getting started

First you need to sign up to Pushpad and create a project there.

Then set your authentication credentials and project:

```rust
let client = Client::builder("AUTH_TOKEN").project_id(123).build()?;
```

- `AUTH_TOKEN` can be found in the user account settings.
- `PROJECT_ID` can be found in the project settings. If your application uses multiple projects, you can pass the project ID to functions with `for_project`.

```rust
let res = client
    .notifications()
    .for_project(123)
    .create(&NotificationCreateParams::new().body("Your message"))
    .await?;

let notifications = client
    .notifications()
    .for_project(123)
    .list(&NotificationListParams::new().page(1))
    .await?;

// ...
```

## Collecting user subscriptions to push notifications

You can subscribe the users to your notifications using the Javascript SDK, as described in the [getting started guide](https://pushpad.xyz/docs/pushpad_pro_getting_started).

If you need to generate the HMAC signature for the `uid` you can use this helper:

```rust
let s = client.signature_for("CURRENT_USER_ID");
println!("User ID Signature: {s}");
```

## Sending push notifications

Use `client.notifications().create()` (or the `send()` alias) to create and send a notification:

```rust
let n = NotificationCreateParams::new()
    // required, the main content of the notification
    .body("Hello world!")

    // optional, the title of the notification (defaults to your project name)
    .title("Website Name")

    // optional, open this link on notification click (defaults to your project website)
    .target_url("https://example.com")

    // optional, the icon of the notification (defaults to the project icon)
    .icon_url("https://example.com/assets/icon.png")

    // optional, the small icon displayed in the status bar (defaults to the project badge)
    .badge_url("https://example.com/assets/badge.png")

    // optional, an image to display in the notification content
    // see https://pushpad.xyz/docs/sending_images
    .image_url("https://example.com/assets/image.png")

    // optional, drop the notification after this number of seconds if a device is offline
    .ttl(604800)

    // optional, prevent Chrome on desktop from automatically closing the notification after a few seconds
    .require_interaction(true)

    // optional, enable this option if you want a mute notification without any sound
    .silent(false)

    // optional, enable this option only for time-sensitive alerts (e.g. incoming phone call)
    .urgent(false)

    // optional, a string that is passed as an argument to action button callbacks
    .custom_data("123")

    // optional, add some action buttons to the notification
    // see https://pushpad.xyz/docs/action_buttons
    .actions([
        NotificationAction::new()
            .title("My Button 1") // required
            .target_url("https://example.com/button-link") // optional
            .icon("https://example.com/assets/button-icon.png") // optional
            .action("myActionName"), // optional
    ])

    // optional, bookmark the notification in the Pushpad dashboard (e.g. to highlight manual notifications)
    .starred(true)

    // optional, use this option only if you need to create scheduled notifications (max 5 days)
    // see https://pushpad.xyz/docs/schedule_notifications
    .send_at(send_at) // let send_at: Timestamp = "2022-12-25T00:00:00Z".parse().unwrap();

    // optional, add the notification to custom categories for stats aggregation
    // see https://pushpad.xyz/docs/monitoring
    .custom_metrics(["examples", "another_metric"]); // up to 3 metrics per notification

let res = client.notifications().create(&n).await?;

// TARGETING:
// You can use UIDs and Tags for sending the notification only to a specific audience...

// deliver to a user
let n = NotificationCreateParams::new()
    .body("Hi user1")
    .uids(["user1"]);
let res = client.notifications().create(&n).await?;

// deliver to a group of users
let n = NotificationCreateParams::new()
    .body("Hi users")
    .uids(["user1", "user2", "user3"]);
let res = client.notifications().create(&n).await?;

// deliver to some users only if they have a given preference
// e.g. only "users" who have a interested in "events" will be reached
let n = NotificationCreateParams::new()
    .body("New event")
    .uids(["user1", "user2"])
    .tags(["events"]);
let res = client.notifications().create(&n).await?;

// deliver to segments
// e.g. any subscriber that has the tag "segment1" OR "segment2"
let n = NotificationCreateParams::new()
    .body("Example")
    .tags(["segment1", "segment2"]);
let res = client.notifications().create(&n).await?;

// you can use boolean expressions
// they can include parentheses and the operators !, &&, || (from highest to lowest precedence)
// https://pushpad.xyz/docs/tags
let n = NotificationCreateParams::new()
    .body("Example")
    .tags(["zip_code:28865 && !optout:local_events || friend_of:Organizer123"]);
let res = client.notifications().create(&n).await?;

let n = NotificationCreateParams::new()
    .body("Example")
    .tags(["tag1 && tag2", "tag3"]); // equal to 'tag1 && tag2 || tag3'
let res = client.notifications().create(&n).await?;

// deliver to everyone
let n = NotificationCreateParams::new().body("Hello everybody");
let res = client.notifications().create(&n).await?;
```

You can set the default values for most fields in the project settings. See also [the docs](https://pushpad.xyz/docs/rest_api#notifications_api_docs) for more information about notification fields.

If you try to send a notification to a user ID, but that user is not subscribed, that ID is simply ignored.

These fields are returned by the API:

```rust
let res = client.notifications().create(&n).await?;

// Notification ID
println!("{}", res.id); // => 1000

// Estimated number of devices that will receive the notification
// Not available for notifications that use send_at
println!("{:?}", res.scheduled); // => Some(5)

// Available only if you specify some user IDs (uids) in the request:
// it indicates which of those users are subscribed to notifications.
// Not available for notifications that use send_at
println!("{:?}", res.uids); // => Some(["user1", "user2"])

// The time when the notification will be sent.
// Available for notifications that use send_at
println!("{:?}", res.send_at); // => Some(2025-10-30T10:09:00Z)

// Note:
// when a field is not available in the response, it is set to None
```

## Getting push notification data

You can retrieve data for past notifications:

```rust
let n = client.notifications().get(42).await?;

// get basic attributes
println!("{}", n.id); // => 42
println!("{}", n.title); // => Foo Bar
println!("{}", n.body); // => Lorem ipsum dolor sit amet, consectetur adipiscing elit.
println!("{}", n.target_url); // => https://example.com
println!("{}", n.ttl); // => 604800
println!("{}", n.require_interaction); // => false
println!("{}", n.silent); // => false
println!("{}", n.urgent); // => false
println!("{:?}", n.icon_url); // => Some("https://example.com/assets/icon.png")
println!("{:?}", n.badge_url); // => Some("https://example.com/assets/badge.png")
println!("{}", n.created_at); // => 2025-07-06 10:09:14 UTC

// get statistics
println!("{}", n.scheduled_count); // => 1
println!("{}", n.successfully_sent_count); // => 4
println!("{}", n.opened_count); // => 2
```

Or for multiple notifications of a project at once:

```rust
let notifications = client
    .notifications()
    .list(&NotificationListParams::new().page(1))
    .await?;

// same attributes as for single notification in example above
println!("{}", notifications[0].id); // => 42
println!("{}", notifications[0].title); // => Foo Bar
```

The REST API paginates the result set. You can pass a `page` parameter to get the full list in multiple requests.

```rust
let notifications = client
    .notifications()
    .list(&NotificationListParams::new().page(2))
    .await?;
```

## Scheduled notifications

You can create scheduled notifications that will be sent in the future:

```rust
use pushpad::jiff::{SignedDuration, Timestamp};

let send_at = Timestamp::now() + SignedDuration::from_secs(60);

let scheduled = client
    .notifications()
    .create(
        &NotificationCreateParams::new()
            .body("This notification will be sent after 60 seconds")
            .send_at(send_at),
    )
    .await?;
```

You can also cancel a scheduled notification:

```rust
client.notifications().cancel(scheduled.id).await?;
```

## Getting subscription count

You can retrieve the number of subscriptions for a given project, optionally filtered by `tags` or `uids`:

```rust
let total_count = client
    .subscriptions()
    .count(&SubscriptionCountParams::new())
    .await?;
println!("{total_count}"); // => 100

let total_count = client
    .subscriptions()
    .count(&SubscriptionCountParams::new().uids(["user1"]))
    .await?;
println!("{total_count}"); // => 2

let total_count = client
    .subscriptions()
    .count(&SubscriptionCountParams::new().tags(["sports"]))
    .await?;
println!("{total_count}"); // => 10

let total_count = client
    .subscriptions()
    .count(&SubscriptionCountParams::new().tags(["sports && travel"]))
    .await?;
println!("{total_count}"); // => 5

let total_count = client
    .subscriptions()
    .count(
        &SubscriptionCountParams::new()
            .uids(["user1"])
            .tags(["sports && travel"]),
    )
    .await?;
println!("{total_count}"); // => 1
```

## Getting push subscription data

You can retrieve the subscriptions for a given project, optionally filtered by `tags` or `uids`:

```rust
let subscriptions = client
    .subscriptions()
    .list(&SubscriptionListParams::new())
    .await?;

let subscriptions = client
    .subscriptions()
    .list(&SubscriptionListParams::new().uids(["user1"]))
    .await?;

let subscriptions = client
    .subscriptions()
    .list(&SubscriptionListParams::new().tags(["sports"]))
    .await?;

let subscriptions = client
    .subscriptions()
    .list(&SubscriptionListParams::new().tags(["sports && travel"]))
    .await?;

let subscriptions = client
    .subscriptions()
    .list(
        &SubscriptionListParams::new()
            .uids(["user1"])
            .tags(["sports && travel"]),
    )
    .await?;
```

The REST API paginates the result set. You can pass `page` and `per_page` parameters to get the full list in multiple requests.

```rust
let subscriptions = client
    .subscriptions()
    .list(&SubscriptionListParams::new().page(2))
    .await?;
```

You can also retrieve the data of a specific subscription if you already know its id:

```rust
let subscription = client.subscriptions().get(123).await?;
```

## Updating push subscription data

Usually you add data, like user IDs and tags, to the push subscriptions using the [JavaScript SDK](https://pushpad.xyz/docs/javascript_sdk_reference) in the frontend.

However you can also update the subscription data from your server:

```rust
let subscriptions = client
    .subscriptions()
    .list(&SubscriptionListParams::new().uids(["user1"]))
    .await?;

for s in subscriptions {
    // update the user ID associated to the push subscription
    client
        .subscriptions()
        .update(s.id, &SubscriptionUpdateParams::new().uid("myuser1"))
        .await?;

    // update the tags associated to the push subscription
    let mut tags = s.tags.clone();
    tags.push("another_tag".to_owned());
    client
        .subscriptions()
        .update(s.id, &SubscriptionUpdateParams::new().tags(tags))
        .await?;
}
```

## Importing push subscriptions

If you need to [import](https://pushpad.xyz/docs/import) some existing push subscriptions (from another service to Pushpad, or from your backups) or if you simply need to create some test data, you can use this method:

```rust
let created_subscription = client
    .subscriptions()
    .create(
        &SubscriptionCreateParams::new()
            .endpoint("https://example.com/push/f7Q1Eyf7EyfAb1")
            .p256dh("BCQVDTlYWdl05lal3lG5SKr3VxTrEWpZErbkxWrzknHrIKFwihDoZpc_2sH6Sh08h-CacUYI-H8gW4jH-uMYZQ4=")
            .auth("cdKMlhgVeSPzCXZ3V7FtgQ==")
            .uid("exampleUid")
            .tags(["exampleTag1", "exampleTag2"]),
    )
    .await?;
```

Please note that this is not the standard way to collect subscriptions on Pushpad: usually you subscribe the users to the notifications using the [JavaScript SDK](https://pushpad.xyz/docs/javascript_sdk_reference) in the frontend.

## Deleting push subscriptions

Usually you unsubscribe a user from push notifications using the [JavaScript SDK](https://pushpad.xyz/docs/javascript_sdk_reference) in the frontend (recommended).

However you can also delete the subscriptions using this library. Be careful, the subscriptions are permanently deleted!

```rust
client.subscriptions().delete(id).await?;
```

## Managing projects

Projects are usually created manually from the Pushpad dashboard. However you can also create projects from code if you need advanced automation or if you manage [many different domains](https://pushpad.xyz/docs/multiple_domains).

```rust
let created_project = client
    .projects()
    .create(
        &ProjectCreateParams::new()
            // required attributes
            .sender_id(123)
            .name("My project")
            .website("https://example.com")
            // optional configurations
            .icon_url("https://example.com/icon.png")
            .badge_url("https://example.com/badge.png")
            .notifications_ttl(604800)
            .notifications_require_interaction(false)
            .notifications_silent(false),
    )
    .await?;
```

You can also find, update and delete projects:

```rust
let projects = client.projects().list().await?;
for p in &projects {
    println!("Project {}: {}", p.id, p.name);
}

let existing_project = client.projects().get(123).await?;

let updated_project = client
    .projects()
    .update(
        existing_project.id,
        &ProjectUpdateParams::new().name("The New Project Name"),
    )
    .await?;

client.projects().delete(existing_project.id).await?;
```

## Managing senders

Senders are usually created manually from the Pushpad dashboard. However you can also create senders from code.

```rust
let created_sender = client
    .senders()
    .create(
        &SenderCreateParams::new()
            // required attributes
            .name("My sender")
            // optional configurations
            // do not include these fields if you want to generate them automatically
            .vapid_private_key("-----BEGIN EC PRIVATE KEY----- ...")
            .vapid_public_key("-----BEGIN PUBLIC KEY----- ..."),
    )
    .await?;
```

You can also find, update and delete senders:

```rust
let senders = client.senders().list().await?;
for s in &senders {
    println!("Sender {}: {}", s.id, s.name);
}

let existing_sender = client.senders().get(987).await?;

let updated_sender = client
    .senders()
    .update(
        existing_sender.id,
        &SenderUpdateParams::new().name("The New Sender Name"),
    )
    .await?;

client.senders().delete(existing_sender.id).await?;
```

## Error handling

API requests can return errors, described by a `pushpad::Error::Api` that exposes the HTTP status code and response body. Network issues and other errors return the other variants of `pushpad::Error`.

```rust
let n = NotificationCreateParams::new().body("Hello");
match client.notifications().create(&n).await {
    Ok(res) => println!("{}", res.id),
    Err(pushpad::Error::Api(api_err)) => { // HTTP error from the API
        println!("{} {}", api_err.status, api_err.body);
    }
    Err(err) => { // network error or other errors
        println!("{err}");
    }
}
```

## Documentation

- Pushpad REST API reference: https://pushpad.xyz/docs/rest_api
- Getting started guide (for collecting subscriptions): https://pushpad.xyz/docs/pushpad_pro_getting_started
- JavaScript SDK reference (frontend): https://pushpad.xyz/docs/javascript_sdk_reference

## License

The library is available as open source under the terms of the [MIT License](https://opensource.org/licenses/MIT).
