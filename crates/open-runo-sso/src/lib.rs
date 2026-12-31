//! OpenID Connect single sign-on as a relying party: Authorization Code flow
//! with PKCE (S256), following RFC 9700 and OpenID Connect Core.
//!
//! No HTTP client lives here (same choice as `open_runo_security::oidc`).
//! The server does three things over HTTPS and hands the bodies in:
//! fetch the discovery document and the JWKS, and POST [`Exchange::form`]
//! to [`Exchange::url`].
//!
//! State is kept in memory, so this serves a single instance.

use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use base64::Engine as _;
use ring::rand::SecureRandom;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a started login may take.
const LOGIN_TTL: Duration = Duration::from_secs(600);
/// Cap on unfinished logins, so anonymous requests cannot grow memory.
const MAX_PENDING: usize = 1000;
/// Oldest `iat` accepted for a freshly issued ID token.
const MAX_TOKEN_AGE: u64 = 600;
const CLOCK_SKEW: u64 = 60;

/// Why a login was refused. The text is for logs; show users a generic message.
#[derive(Debug, PartialEq, Eq)]
pub struct Error(pub &'static str);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

/// The parts of `/.well-known/openid-configuration` that are used.
#[derive(Debug, Clone, Deserialize)]
pub struct Provider {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub jwks_uri: String,
    #[serde(default)]
    code_challenge_methods_supported: Vec<String>,
    #[serde(default)]
    authorization_response_iss_parameter_supported: bool,
}

impl Provider {
    /// `expected_issuer` is the configured value; the document must repeat it.
    pub fn from_discovery(expected_issuer: &str, json: &str) -> Result<Self> {
        let p: Self =
            serde_json::from_str(json).map_err(|_| Error("unreadable discovery document"))?;
        if p.issuer != expected_issuer {
            return Err(Error("issuer does not match the configuration"));
        }
        let urls = [
            &p.issuer,
            &p.authorization_endpoint,
            &p.token_endpoint,
            &p.jwks_uri,
        ];
        if !urls
            .iter()
            .all(|u| u.starts_with("https://") && !u.contains('#'))
        {
            return Err(Error("provider URLs must be https"));
        }
        // Providers may omit the list; one that publishes it without S256 is refused.
        let methods = &p.code_challenge_methods_supported;
        if !methods.is_empty() && !methods.iter().any(|m| m == "S256") {
            return Err(Error("provider does not support PKCE S256"));
        }
        Ok(p)
    }
}

/// This application as registered at the provider.
#[derive(Clone)]
pub struct Client {
    pub id: String,
    /// `None` for a public client; PKCE is used either way.
    pub secret: Option<String>,
    /// Must be byte for byte what is registered.
    pub redirect_uri: String,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

struct Pending {
    browser: String,
    nonce: String,
    verifier: String,
    started: SystemTime,
}

/// Send the browser to `url` and set `cookie` on the same response.
#[derive(Debug)]
pub struct Start {
    pub url: String,
    pub cookie: String,
}

/// The token request to make. Holds secrets: do not log it.
pub struct Exchange {
    pub url: String,
    /// `application/x-www-form-urlencoded` body.
    pub form: String,
    nonce: String,
}

impl std::fmt::Debug for Exchange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Exchange").finish_non_exhaustive()
    }
}

/// Who signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub issuer: String,
    /// Stable per provider. Key accounts on (issuer, subject), never on email.
    pub subject: String,
    /// Present only when the provider says it verified the address.
    pub verified_email: Option<String>,
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    aud: serde_json::Value,
    #[serde(default)]
    azp: Option<String>,
    nonce: String,
    iat: u64,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
}

#[derive(Deserialize)]
struct Tokens {
    id_token: String,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    kty: String,
    #[serde(default)]
    kid: Option<String>,
    #[serde(default, rename = "use")]
    usage: Option<String>,
    #[serde(default)]
    n: String,
    #[serde(default)]
    e: String,
}

/// One provider and one client.
pub struct Sso {
    provider: Provider,
    client: Client,
    pending: Mutex<HashMap<String, Pending>>,
}

impl std::fmt::Debug for Sso {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sso").finish_non_exhaustive()
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 256 random bits, base64url (43 characters, the PKCE minimum).
fn random() -> Result<String> {
    let mut bytes = [0u8; 32];
    ring::rand::SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| Error("no randomness available"))?;
    Ok(B64.encode(bytes))
}

fn sha256(s: &str) -> String {
    B64.encode(ring::digest::digest(&ring::digest::SHA256, s.as_bytes()))
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(b).to_string()
            },
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn form(pairs: &[(&str, &str)]) -> String {
    let parts: Vec<String> = pairs
        .iter()
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect();
    parts.join("&")
}

fn cookie(name: &str, value: &str, max_age: u64) -> String {
    format!("{name}={value}; Path=/; Max-Age={max_age}; Secure; HttpOnly; SameSite=Lax")
}

const LOGIN_COOKIE: &str = "__Host-sso-login";
const SESSION_COOKIE: &str = "__Host-sso-session";

/// Reads one cookie from a `Cookie` request header.
fn read_cookie<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    header
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find_map(|(k, v)| (k == name).then_some(v))
}

impl Sso {
    pub fn new(provider: Provider, client: Client) -> Self {
        Self {
            provider,
            client,
            pending: Mutex::new(HashMap::new()),
        }
    }

    /// Begins a login. `state`, `nonce` and the verifier are new every time.
    pub fn start(&self, now: SystemTime) -> Result<Start> {
        let (state, nonce, verifier, browser) = (random()?, random()?, random()?, random()?);
        let query = form(&[
            ("response_type", "code"),
            ("client_id", &self.client.id),
            ("redirect_uri", &self.client.redirect_uri),
            ("scope", "openid email"),
            ("state", &state),
            ("nonce", &nonce),
            ("code_challenge", &sha256(&verifier)),
            ("code_challenge_method", "S256"),
        ]);
        let endpoint = &self.provider.authorization_endpoint;
        let join = if endpoint.contains('?') { '&' } else { '?' };
        let url = format!("{endpoint}{join}{query}");
        let cookie = cookie(LOGIN_COOKIE, &browser, LOGIN_TTL.as_secs());

        let mut pending = lock(&self.pending);
        pending.retain(|_, p| fresh(p.started, now));
        if pending.len() >= MAX_PENDING {
            return Err(Error("too many logins in progress"));
        }
        pending.insert(
            state,
            Pending {
                browser,
                nonce,
                verifier,
                started: now,
            },
        );
        Ok(Start { url, cookie })
    }

    /// Checks the redirect back and builds the token request. A `state` works
    /// once, and only in the browser that started the login.
    pub fn callback(
        &self,
        code: &str,
        state: &str,
        iss: Option<&str>,
        cookie_header: &str,
        now: SystemTime,
    ) -> Result<Exchange> {
        // Mix-up defence (RFC 9207).
        match iss {
            Some(i) if i != self.provider.issuer => return Err(Error("wrong issuer")),
            None if self.provider.authorization_response_iss_parameter_supported => {
                return Err(Error("missing issuer"));
            },
            _ => {},
        }
        let browser = read_cookie(cookie_header, LOGIN_COOKIE).ok_or(Error("no login cookie"))?;
        let mut pending = lock(&self.pending);
        // Checked before removal, so another browser cannot cancel this login.
        if pending.get(state).is_none_or(|p| p.browser != browser) {
            return Err(Error("unknown state"));
        }
        let p = pending.remove(state).ok_or(Error("unknown state"))?;
        drop(pending);
        if !fresh(p.started, now) {
            return Err(Error("login expired"));
        }
        if code.is_empty() {
            return Err(Error("no code"));
        }
        let mut pairs = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", self.client.redirect_uri.as_str()),
            ("client_id", self.client.id.as_str()),
            ("code_verifier", p.verifier.as_str()),
        ];
        if let Some(secret) = &self.client.secret {
            pairs.push(("client_secret", secret));
        }
        Ok(Exchange {
            url: self.provider.token_endpoint.clone(),
            form: form(&pairs),
            nonce: p.nonce,
        })
    }

    /// Verifies the ID token in the token endpoint's answer (RS256 only).
    pub fn finish(
        &self,
        exchange: Exchange,
        token_json: &str,
        jwks_json: &str,
        now: SystemTime,
    ) -> Result<Identity> {
        let tokens: Tokens = serde_json::from_str(token_json).map_err(|_| Error("no ID token"))?;
        let header =
            open_runo_jwt::decode_header(&tokens.id_token).map_err(|_| Error("bad ID token"))?;
        let jwks: Jwks = serde_json::from_str(jwks_json).map_err(|_| Error("bad key set"))?;
        let mut usable = jwks.keys.iter().filter(|k| {
            k.kty == "RSA"
                && k.usage.as_deref().is_none_or(|u| u == "sig")
                && header
                    .kid
                    .as_ref()
                    .is_none_or(|kid| k.kid.as_ref() == Some(kid))
        });
        let (Some(jwk), None) = (usable.next(), usable.next()) else {
            return Err(Error("no single matching key"));
        };
        let key = open_runo_jwt::RsaPublicKey::from_components(&jwk.n, &jwk.e)
            .map_err(|_| Error("bad key"))?;
        let rules = open_runo_jwt::Validation {
            leeway: 0,
            issuer: Some(self.provider.issuer.clone()),
            audience: Some(self.client.id.clone()),
        };
        let c: Claims = open_runo_jwt::decode_rs256(&tokens.id_token, &key, &rules)
            .map_err(|_| Error("ID token rejected"))?;

        if c.nonce != exchange.nonce {
            return Err(Error("wrong nonce"));
        }
        let others = c.aud.as_array().is_some_and(|a| a.len() > 1);
        if (others && c.azp.is_none()) || c.azp.is_some_and(|a| a != self.client.id) {
            return Err(Error("wrong authorized party"));
        }
        let t = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if c.iat > t + CLOCK_SKEW || c.iat + MAX_TOKEN_AGE < t {
            return Err(Error("ID token not fresh"));
        }
        if c.sub.is_empty() {
            return Err(Error("no subject"));
        }
        Ok(Identity {
            issuer: c.iss,
            subject: c.sub,
            verified_email: c.email.filter(|_| c.email_verified),
        })
    }
}

fn fresh(started: SystemTime, now: SystemTime) -> bool {
    now.duration_since(started).is_ok_and(|age| age < LOGIN_TTL)
}

/// Server-side sessions; the cookie carries only a random id.
pub struct Sessions {
    ttl: Duration,
    live: Mutex<HashMap<String, (Identity, SystemTime)>>,
}

impl std::fmt::Debug for Sessions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sessions").finish_non_exhaustive()
    }
}

impl Sessions {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            live: Mutex::new(HashMap::new()),
        }
    }

    /// Returns the `Set-Cookie` value. Call only after your own authorization
    /// check (for example: the user is active in the SCIM store).
    pub fn open(&self, who: Identity, now: SystemTime) -> Result<String> {
        let id = random()?;
        let set = cookie(SESSION_COOKIE, &id, self.ttl.as_secs());
        let mut live = lock(&self.live);
        live.retain(|_, (_, until)| *until > now);
        live.insert(sha256(&id), (who, now + self.ttl));
        Ok(set)
    }

    pub fn find(&self, cookie_header: &str, now: SystemTime) -> Option<Identity> {
        let id = read_cookie(cookie_header, SESSION_COOKIE)?;
        let live = lock(&self.live);
        let (who, until) = live.get(&sha256(id))?;
        (*until > now).then(|| who.clone())
    }

    /// Logout. Returns the `Set-Cookie` value that clears the cookie.
    pub fn close(&self, cookie_header: &str) -> String {
        if let Some(id) = read_cookie(cookie_header, SESSION_COOKIE) {
            lock(&self.live).remove(&sha256(id));
        }
        cookie(SESSION_COOKIE, "", 0)
    }

    /// Ends every session of one user, for SCIM deprovisioning.
    pub fn revoke(&self, issuer: &str, subject: &str) {
        lock(&self.live).retain(|_, (w, _)| w.issuer != issuer || w.subject != subject);
    }
}

#[cfg(test)]
mod tests;
