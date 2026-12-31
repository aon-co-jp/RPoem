use super::*;
use serde_json::{json, Value};

const PEM: &str = include_str!("../../open-runo-security/testdata/test_rsa.pem");
const JWKS: &str = include_str!("../../open-runo-security/testdata/test_jwks.json");
const ISS: &str = "https://idp.example.com";

fn discovery() -> Value {
    json!({
        "issuer": ISS,
        "authorization_endpoint": "https://idp.example.com/auth",
        "token_endpoint": "https://idp.example.com/token",
        "jwks_uri": "https://idp.example.com/keys",
        "code_challenge_methods_supported": ["S256"],
    })
}

fn sso() -> Sso {
    let provider = Provider::from_discovery(ISS, &discovery().to_string()).unwrap();
    let client = Client {
        id: "app".into(),
        secret: Some("s3cret&=".into()),
        redirect_uri: "https://app.example.com/callback".into(),
    };
    Sso::new(provider, client)
}

fn param<'a>(url: &'a str, name: &str) -> &'a str {
    url.split(['?', '&'])
        .find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
        .unwrap()
}

fn browser(start: &Start) -> String {
    start.cookie.split(';').next().unwrap().to_string()
}

/// Runs a login and lets `edit` tamper with the ID token claims.
fn login(edit: impl FnOnce(&mut Value)) -> Result<Identity> {
    let sso = sso();
    let now = SystemTime::now();
    let t = now.duration_since(UNIX_EPOCH).unwrap().as_secs();
    let start = sso.start(now)?;
    let state = param(&start.url, "state");
    let exchange = sso.callback("code", state, None, &browser(&start), now)?;
    let mut claims = json!({
        "iss": ISS, "sub": "alice", "aud": "app", "exp": t + 300, "iat": t,
        "nonce": param(&start.url, "nonce"),
        "email": "alice@example.com", "email_verified": true,
    });
    edit(&mut claims);
    let der = open_runo_jwt::pem_to_der(PEM).unwrap();
    let token = open_runo_jwt::encode_rs256(&claims, Some("test-key-1"), &der).unwrap();
    sso.finish(
        exchange,
        &json!({ "id_token": token }).to_string(),
        JWKS,
        now,
    )
}

#[test]
fn a_good_login_succeeds() {
    let who = login(|_| {}).unwrap();
    assert_eq!(who.subject, "alice");
    assert_eq!(who.verified_email.as_deref(), Some("alice@example.com"));
}

#[test]
fn bad_claims_are_refused() {
    for (key, value) in [
        ("iss", json!("https://evil.example.com")),
        ("aud", json!("other")),
        ("aud", json!(["app", "other"])),
        ("azp", json!("other")),
        ("nonce", json!("replayed")),
        ("iat", json!(1)),
        ("exp", json!(1)),
        ("sub", json!("")),
    ] {
        assert!(login(|c| c[key] = value).is_err(), "{key} was accepted");
    }
}

#[test]
fn an_unverified_email_is_dropped() {
    let who = login(|c| c["email_verified"] = json!(false)).unwrap();
    assert_eq!(who.verified_email, None);
}

#[test]
fn state_is_single_use_and_bound_to_the_browser() {
    let sso = sso();
    let now = SystemTime::now();
    let start = sso.start(now).unwrap();
    let state = param(&start.url, "state");
    assert!(sso
        .callback("c", state, None, "__Host-sso-login=x", now)
        .is_err());
    assert!(sso
        .callback(
            "c",
            state,
            Some("https://evil.example.com"),
            &browser(&start),
            now
        )
        .is_err());
    let exchange = sso
        .callback("c", state, Some(ISS), &browser(&start), now)
        .unwrap();
    assert!(exchange.form.contains("client_secret=s3cret%26%3D"));
    assert!(sso
        .callback("c", state, Some(ISS), &browser(&start), now)
        .is_err());

    let late = sso.start(now).unwrap();
    let after = now + LOGIN_TTL;
    assert!(sso
        .callback("c", param(&late.url, "state"), None, &browser(&late), after)
        .is_err());
}

#[test]
fn unsafe_providers_are_refused() {
    for (key, value) in [
        ("issuer", json!("https://other.example.com")),
        ("token_endpoint", json!("http://idp.example.com/token")),
        ("code_challenge_methods_supported", json!(["plain"])),
    ] {
        let mut d = discovery();
        d[key] = value;
        assert!(
            Provider::from_discovery(ISS, &d.to_string()).is_err(),
            "{key}"
        );
    }
}

#[test]
fn sessions_expire_close_and_revoke() {
    let sessions = Sessions::new(Duration::from_secs(60));
    let now = SystemTime::now();
    let who = Identity {
        issuer: ISS.into(),
        subject: "a".into(),
        verified_email: None,
    };
    let open = || {
        sessions
            .open(who.clone(), now)
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string()
    };

    let first = open();
    assert_eq!(sessions.find(&first, now), Some(who.clone()));
    assert_eq!(sessions.find(&first, now + Duration::from_secs(60)), None);
    sessions.close(&first);
    assert_eq!(sessions.find(&first, now), None);

    let second = open();
    sessions.revoke(ISS, "a");
    assert_eq!(sessions.find(&second, now), None);
}
