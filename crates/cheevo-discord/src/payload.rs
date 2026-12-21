use cheevo_core::presence::Activity;
use discord_rich_presence::activity::{
    Activity as Payload, ActivityType, Assets, Button, Party, StatusDisplayType, Timestamps,
};
use serde_json::{Value, json};

use crate::APP_ID;

pub fn handshake() -> Value {
    json!({ "v": 1, "client_id": APP_ID })
}

pub fn set_activity(activity: Option<&Activity>, nonce: &str) -> Value {
    json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": activity.map(payload) },
        "nonce": nonce,
    })
}

fn payload(activity: &Activity) -> Payload<'_> {
    let mut assets = Assets::new()
        .large_text(&activity.large_text)
        .small_text(&activity.small_text);
    if let Some(image) = &activity.large_image {
        assets = assets.large_image(image);
    }
    if let Some(image) = &activity.small_image {
        assets = assets.small_image(image);
    }
    let buttons = activity
        .buttons
        .iter()
        .map(|button| Button::new(&button.label, &button.url))
        .collect();
    let mut payload = Payload::new()
        .activity_type(ActivityType::Playing)
        .status_display_type(StatusDisplayType::Name)
        .name(&activity.name)
        .state(&activity.state)
        .assets(assets)
        .buttons(buttons);
    if let Some(details) = &activity.details {
        payload = payload.details(details);
    }
    if let Some(started_at) = activity.started_at {
        payload = payload.timestamps(Timestamps::new().start(started_at * 1000));
    }
    if let Some(party) = &activity.party {
        let size = [party.size, party.max].map(|count| count.try_into().unwrap_or(i32::MAX));
        payload = payload.party(Party::new().id(&party.id).size(size));
    }
    payload
}
