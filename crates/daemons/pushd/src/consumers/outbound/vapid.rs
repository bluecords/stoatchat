use std::{collections::HashMap, sync::Arc, time::Duration};

use crate::utils::Consumer;

use anyhow::{anyhow, bail, Result};
use async_trait::async_trait;
use base64::{
    engine::{self},
    Engine as _,
};
use lapin::{message::Delivery, Channel as AMQPChannel, Connection};
use revolt_database::{events::rabbit::*, util::format_display_name, Database};
use web_push::{
    ContentEncoding, IsahcWebPushClient, SubscriptionInfo, SubscriptionKeys, Urgency,
    VapidSignatureBuilder, WebPushClient, WebPushError, WebPushMessage, WebPushMessageBuilder,
};

/// Host portion of a push endpoint, for log context.
///
/// Which push service rejected a message is the single most useful fact when
/// diagnosing web push, and it is the one thing the error itself never carries.
fn endpoint_host(endpoint: &str) -> &str {
    endpoint
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(endpoint)
        .split('/')
        .next()
        .unwrap_or("unknown")
}

/// Largest payload we send. Two limits apply, and both are reported as "Maximum
/// allowed payload size is 3070 characters":
/// - the web push library rejects any plaintext over 3052 bytes (seen 2026-09-30);
/// - Mozilla answers 413 for Firefox on Android when the encrypted message, as
///   base64, is over 4096 characters. Encryption pads the plaintext up to the
///   next multiple of 128 bytes and adds 102, so the real ceiling is 2943: one
///   byte more pads to 3072 and is refused. (Payloads just under the old cap of
///   3000 were refused 8 times, 2026-11-17 to 11-27.)
const MAX_PUSH_PAYLOAD_BYTES: usize = 2900;

/// How long to wait before each new attempt when a push could not be delivered
/// to the push service. The queue is consumed without acknowledgements, so a
/// push that is given up on here is lost for good.
const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_secs(2),
    Duration::from_secs(10),
    Duration::from_secs(30),
];

/// Longest wait we accept when the push service itself says when to come back.
const MAX_RETRY_AFTER: Duration = Duration::from_secs(120);

/// How long to wait before trying again after `err`, or `None` when trying again
/// cannot help or `failures` attempts are already enough.
///
/// Only failures of the connection or of the push service are retried. A dropped
/// connection surfaces as `Unspecified` ("An unknown error happened encrypting
/// the message", which is misleading): it fails every push in flight to that
/// service at once, 9 of them on 2026-11-27.
fn retry_delay(err: &WebPushError, failures: usize) -> Option<Duration> {
    let delay = *RETRY_DELAYS.get(failures.checked_sub(1)?)?;

    match err {
        WebPushError::Unspecified | WebPushError::IoError => Some(delay),
        WebPushError::ServerError(retry_after) => {
            Some(delay.max(retry_after.unwrap_or_default().min(MAX_RETRY_AFTER)))
        }
        _ => None,
    }
}

/// Length of the notification text kept when a payload is still too big after
/// everything the service worker does not read has been dropped.
const SHRUNK_BODY_CHARS: usize = 300;

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }

    let mut out: String = text.chars().take(max_chars).collect();
    out.push('…');
    out
}

/// Where a friend-request push should take the member: the Friends page, which
/// lists incoming requests. Without a `url` the web service worker falls back to
/// the app root, so a tapped notification opened the app but not the request.
fn friends_url(app_host: &str) -> String {
    format!("{}/friends", app_host.trim_end_matches('/'))
}

/// Serialise a message notification so it always fits in a push.
///
/// A payload that already fits is sent untouched. Otherwise it is rebuilt from
/// only what the web service worker reads (title, author, icon, tag, url, body,
/// and the channel's type and name), so the result no longer depends on how big
/// the embedded message or channel are (mention lists, member roles, channel
/// permissions...). The body is only shortened if that is still not enough.
fn fit_payload(value: serde_json::Value) -> Result<String> {
    let json = serde_json::to_string(&value)?;
    if json.len() <= MAX_PUSH_PAYLOAD_BYTES {
        return Ok(json);
    }

    let pick = |key: &str| value.get(key).cloned().unwrap_or(serde_json::Value::Null);
    let channel = value.get("channel");
    let channel_field = |key: &str| {
        channel
            .and_then(|c| c.get(key))
            .cloned()
            .unwrap_or(serde_json::Value::Null)
    };

    let mut minimal = serde_json::json!({
        "title": pick("title"),
        "author": pick("author"),
        "icon": pick("icon"),
        "tag": pick("tag"),
        "url": pick("url"),
        "body": pick("body"),
        "channel": {
            "channel_type": channel_field("channel_type"),
            "name": channel_field("name"),
        },
    });

    let json = serde_json::to_string(&minimal)?;
    if json.len() <= MAX_PUSH_PAYLOAD_BYTES {
        return Ok(json);
    }

    if let Some(body) = minimal.get("body").and_then(|b| b.as_str()).map(str::to_string) {
        minimal["body"] = serde_json::Value::String(truncate_chars(&body, SHRUNK_BODY_CHARS));
    }

    Ok(serde_json::to_string(&minimal)?)
}

#[derive(Clone)]
#[allow(unused)]
pub struct VapidOutboundConsumer {
    db: Database,
    authifier_db: authifier::Database,
    connection: Arc<Connection>,
    channel: Arc<AMQPChannel>,
    client: IsahcWebPushClient,
    pkey: Arc<Vec<u8>>,
}

impl VapidOutboundConsumer {
    /// Sign and encrypt one push for one device.
    fn build_message(
        &self,
        subscription: &SubscriptionInfo,
        payload: &[u8],
    ) -> Result<WebPushMessage, WebPushError> {
        let signature = VapidSignatureBuilder::from_pem(
            std::io::Cursor::new(self.pkey.as_ref()),
            subscription,
        )?
        .build()?;

        let mut builder = WebPushMessageBuilder::new(subscription);
        builder.set_vapid_signature(signature);

        // Without an Urgency header the push service treats a message as
        // "normal", and Android holds normal messages while the phone is idle
        // (Doze) - measured 2026-09-24: Google accepted a mention for a
        // member's Pixel and nothing showed on the phone. Every push we send
        // is a person-directed notification the member expects now.
        builder.set_urgency(Urgency::High);

        // aes128gcm (RFC 8291) is the standard content encoding and the only one
        // Microsoft's WNS accepts — the legacy `AesGcm` draft encoding makes WNS
        // reject every push with 400 Bad Request. Google and Mozilla tolerate the
        // old encoding, which is why this only ever showed up on Windows clients.
        builder.set_payload(ContentEncoding::Aes128Gcm, payload);

        builder.build()
    }
}

#[async_trait]
impl Consumer for VapidOutboundConsumer {
    async fn create(
        db: Database,
        authifier_db: authifier::Database,
        connection: Arc<Connection>,
        channel: Arc<AMQPChannel>,
    ) -> Self {
        let config = revolt_config::config().await;

        if config.pushd.vapid.private_key.is_empty() || config.pushd.vapid.public_key.is_empty() {
            panic!("no Vapid keys present");
        }

        let web_push_private_key = Arc::new(
            engine::general_purpose::URL_SAFE_NO_PAD
                .decode(config.pushd.vapid.private_key)
                .expect("valid `VAPID_PRIVATE_KEY`"),
        );

        Self {
            db,
            authifier_db,
            connection,
            channel,
            client: IsahcWebPushClient::new().unwrap(),
            pkey: web_push_private_key,
        }
    }

    fn channel(&self) -> &Arc<AMQPChannel> {
        &self.channel
    }

    async fn consume(&self, delivery: Delivery) -> Result<()> {
        let payload: PayloadToService = serde_json::from_slice(&delivery.data)?;
        // Kept for pruning: the token is moved into the request below.
        let subscription_auth = payload.token.clone();

        let subscription = SubscriptionInfo {
            endpoint: payload
                .extras
                .get("endpoint")
                .ok_or_else(|| anyhow!("missing endpoint"))?
                .clone(),
            keys: SubscriptionKeys {
                auth: payload.token,
                p256dh: payload
                    .extras
                    .get("p256dh")
                    .ok_or_else(|| anyhow!("missing p256dh"))?
                    .clone(),
            },
        };

        let payload_body = match payload.notification {
            PayloadKind::FRReceived(alert) => {
                let name = alert
                    .from_user
                    .display_name
                    .or(Some(format!(
                        "{}#{}",
                        alert.from_user.username, alert.from_user.discriminator
                    )))
                    .clone()
                    .ok_or_else(|| anyhow!("missing name"))?;

                let mut body = HashMap::new();
                body.insert("body", format!("{} sent you a friend request", name));
                body.insert("url", friends_url(&revolt_config::config().await.hosts.app));

                serde_json::to_string(&body)?
            }
            PayloadKind::FRAccepted(alert) => {
                let name = alert
                    .accepted_user
                    .display_name
                    .or(Some(format!(
                        "{}#{}",
                        alert.accepted_user.username, alert.accepted_user.discriminator
                    )))
                    .clone()
                    .ok_or_else(|| anyhow!("missing name"))?;

                let mut body = HashMap::new();
                body.insert("body", format!("{} accepted your friend request", name));
                body.insert("url", friends_url(&revolt_config::config().await.hosts.app));

                serde_json::to_string(&body)?
            }
            PayloadKind::Generic(alert) => serde_json::to_string(&alert)?,
            PayloadKind::MessageNotification(alert) => fit_payload(serde_json::to_value(&alert)?)?,
            PayloadKind::DmCallStartEnd(alert) => {
                let initiator_name = if let Some(server_id) =
                    self.db.fetch_channel(&alert.channel_id).await?.server()
                {
                    format_display_name(&self.db, &alert.initiator_id, Some(server_id)).await
                } else {
                    format_display_name(&self.db, &alert.initiator_id, None).await
                }?;

                let channel = self.db.fetch_channel(&alert.channel_id).await?;
                let mut body = HashMap::new();

                match channel {
                    revolt_database::Channel::DirectMessage { .. } => {
                        body.insert("body", format!("{} is calling you", initiator_name));
                    }
                    revolt_database::Channel::Group { name, .. } => {
                        body.insert(
                            "body",
                            format!("{} is calling your group, {}", initiator_name, name),
                        );
                    }
                    _ => bail!("Invalid DmCallStart/End channel type"),
                }

                serde_json::to_string(&body)?
            }
            PayloadKind::BadgeUpdate(_) => {
                bail!("Vapid cannot handle badge updates and they should not be sent here.");
            }
        };

        let mut failures = 0;

        let result = loop {
            // Built again for every attempt: sending consumes the message.
            let msg = self
                .build_message(&subscription, payload_body.as_bytes())
                .map_err(|err| {
                    anyhow!(
                        "web push message could not be built for user {} session {}: {}",
                        payload.user_id,
                        payload.session_id,
                        err
                    )
                })?;

            let Err(err) = self.client.send(msg).await else {
                break Ok(());
            };

            failures += 1;
            let Some(delay) = retry_delay(&err, failures) else {
                break Err(err);
            };

            log::warn!(
                "Web push to {} failed for user {} session {} (attempt {}): {}; trying again in {:?}",
                endpoint_host(&subscription.endpoint),
                payload.user_id,
                payload.session_id,
                failures,
                err,
                delay
            );
            tokio::time::sleep(delay).await;
        };

        match result {
            // The subscription is genuinely dead: the credentials are rejected, or
            // the push service says the endpoint is gone. Drop it — the client will
            // re-subscribe on next load.
            Err(err @ (WebPushError::Unauthorized
            | WebPushError::EndpointNotValid
            | WebPushError::EndpointNotFound)) => {
                log::info!(
                    "Removing dead web push subscription for session {}: {}",
                    payload.session_id, err
                );

                if let Err(err) = self
                    .db
                    .remove_push_subscription_if_current(&payload.session_id, &subscription_auth)
                    .await
                {
                    revolt_config::capture_error(&err);
                }
            }
            // Deliberately NOT pruned. A 400 means *we* sent something the push
            // service would not accept, so the subscription is very likely fine and
            // deleting it would destroy a working registration to hide our own bug.
            // Log loudly with the endpoint host so the next one is diagnosable
            // without correlating timestamps by hand.
            Err(err @ WebPushError::BadRequest(_)) => {
                log::error!(
                    "Web push rejected as malformed by {} (session {}): {} — NOT removing the subscription, this is our request, not a dead endpoint.",
                    endpoint_host(&subscription.endpoint),
                    payload.session_id,
                    err
                );

                return Err(err.into());
            }
            // Given up on. Say whose notification was lost and where it was going:
            // the bare error names neither.
            Err(err) => {
                bail!(
                    "Web push to {} for user {} session {} lost after {} attempt(s): {}",
                    endpoint_host(&subscription.endpoint),
                    payload.user_id,
                    payload.session_id,
                    failures,
                    err
                );
            }
            Ok(()) => {
                // Success used to leave no trace, so "never sent" and "sent and
                // lost on the device" looked the same in the logs.
                log::info!(
                    "Web push accepted by {} for user {} session {}",
                    endpoint_host(&subscription.endpoint),
                    payload.user_id,
                    payload.session_id
                );
            }
        };

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn notification(body: &str, content: &str) -> serde_json::Value {
        json!({
            "author": "A", "icon": "i", "body": body, "raw_body": body,
            "tag": "t", "timestamp": 1, "url": "u",
            "message": { "_id": "m", "content": content, "attachments": [], "embeds": [] },
            "channel": { "channel_type": "TextChannel", "name": "general" }
        })
    }

    #[test]
    fn small_payload_is_untouched() {
        let value = notification("hi", "hi");
        let out: serde_json::Value = serde_json::from_str(&fit_payload(value.clone()).unwrap()).unwrap();
        assert_eq!(out, value);
    }

    #[test]
    fn long_message_is_shrunk_below_the_limit_and_keeps_what_the_service_worker_reads() {
        let long = "x".repeat(5000);
        let json = fit_payload(notification(&long, &long)).unwrap();
        assert!(json.len() <= MAX_PUSH_PAYLOAD_BYTES, "was {}", json.len());

        let out: serde_json::Value = serde_json::from_str(&json).unwrap();
        for field in ["author", "icon", "tag", "url"] {
            assert!(out.get(field).is_some(), "{field} missing");
        }
        assert_eq!(out["channel"]["name"], "general");
        assert!(!out["body"].as_str().unwrap().is_empty());
    }

    #[test]
    fn small_body_but_huge_message_and_channel_still_fits() {
        let mut value = notification("hi", "hi");
        let ids: Vec<String> = (0..200).map(|i| format!("01KV3XZ0A4VB2ZTAXE0N{i:05}")).collect();
        value["message"]["mentions"] = json!(ids);
        value["channel"]["description"] = json!("d".repeat(2000));
        let json = fit_payload(value).unwrap();
        assert!(json.len() <= MAX_PUSH_PAYLOAD_BYTES, "was {}", json.len());

        let out: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(out["body"], "hi");
        assert_eq!(out["channel"]["name"], "general");
    }

    #[test]
    fn truncation_never_splits_a_character() {
        let out = truncate_chars(&"é".repeat(400), 300);
        assert_eq!(out.chars().count(), 301);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn largest_payload_fits_mozillas_limit_once_encrypted() {
        // padded to the next multiple of 128 (always at least one byte), then an
        // 86 byte header and a 16 byte tag
        let encrypted = (MAX_PUSH_PAYLOAD_BYTES / 128 + 1) * 128 + 86 + 16;
        assert!((encrypted * 4).div_ceil(3) <= 4096);
    }

    #[test]
    fn dropped_connections_are_retried_then_given_up_on() {
        for (i, delay) in RETRY_DELAYS.iter().enumerate() {
            assert_eq!(retry_delay(&WebPushError::Unspecified, i + 1), Some(*delay));
        }
        assert_eq!(
            retry_delay(&WebPushError::Unspecified, RETRY_DELAYS.len() + 1),
            None
        );
    }

    #[test]
    fn retry_after_is_respected_but_capped() {
        let after = |secs| WebPushError::ServerError(Some(Duration::from_secs(secs)));
        assert_eq!(retry_delay(&after(20), 1), Some(Duration::from_secs(20)));
        assert_eq!(retry_delay(&after(9999), 1), Some(MAX_RETRY_AFTER));
        assert_eq!(
            retry_delay(&WebPushError::ServerError(None), 1),
            Some(RETRY_DELAYS[0])
        );
    }

    #[test]
    fn refusals_are_not_retried() {
        for err in [
            WebPushError::EndpointNotValid,
            WebPushError::EndpointNotFound,
            WebPushError::Unauthorized,
            WebPushError::PayloadTooLarge,
            WebPushError::BadRequest(None),
        ] {
            assert_eq!(retry_delay(&err, 1), None);
        }
    }

    #[test]
    fn friends_url_is_the_friends_page_of_the_app() {
        assert_eq!(friends_url("https://community.nac.social"), "https://community.nac.social/friends");
        assert_eq!(friends_url("https://community.nac.social/"), "https://community.nac.social/friends");
    }
}
