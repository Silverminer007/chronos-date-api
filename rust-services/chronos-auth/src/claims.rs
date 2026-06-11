use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Claims {
    pub sub: String,        // User-ID
    pub exp: u64,           // Ablaufzeit (wird von jsonwebtoken geprüft)
    pub iss: String,        // Issuer — muss deine Keycloak-URL sein
    pub preferred_username: Option<String>,
    pub realm_access: Option<RealmAccess>,
}

#[derive(Debug, Deserialize)]
pub struct RealmAccess {
    pub roles: Vec<String>,
}

impl Claims {
    pub fn has_role(&self, role: &str) -> bool {
        self.realm_access
            .as_ref()
            .map(|ra| ra.roles.iter().any(|r| r == role))
            .unwrap_or(false)
    }
}
