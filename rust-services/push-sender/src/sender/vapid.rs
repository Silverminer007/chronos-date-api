use anyhow::{Context, Result};
use web_push::{
    ContentEncoding, IsahcWebPushClient, SubscriptionInfo, VapidSignatureBuilder,
    WebPushClient, WebPushMessageBuilder,
};

pub struct VapidSender {
    private_key: String,
    mailto: String,
}

impl VapidSender {
    pub fn new(private_key: String, mailto: String) -> Self {
        Self {
            private_key,
            mailto,
        }
    }

    /// Sends a push notification and returns the HTTP status code from the push endpoint.
    pub async fn send(
        &self,
        endpoint: &str,
        p256dh: &str,
        auth: &str,
        payload: &str,
    ) -> Result<u16> {
        let subscription = SubscriptionInfo::new(endpoint, p256dh, auth);

        let mut sig_builder =
            VapidSignatureBuilder::from_base64(&self.private_key, &subscription)
                .context("Failed to build VAPID signature")?;
        sig_builder.add_claim("sub", self.mailto.as_str());
        let signature = sig_builder.build().context("Failed to sign VAPID")?;

        let mut msg_builder = WebPushMessageBuilder::new(&subscription);
        msg_builder.set_payload(ContentEncoding::Aes128Gcm, payload.as_bytes());
        msg_builder.set_vapid_signature(signature);
        let message = msg_builder.build().context("Failed to build push message")?;

        let client = IsahcWebPushClient::new().context("Failed to create web push client")?;
        let response = client
            .send_async(message)
            .await
            .context("Failed to send push notification")?;

        Ok(response.status_code())
    }
}
