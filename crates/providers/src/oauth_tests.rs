use super::*;
use serde_json::json;
#[test]
fn registration_is_one_time_and_bound() {
    let mut account = Account::default();
    account.prepare();
    let a = Attempt::new(12345).unwrap();
    let b = Attempt::new(12345).unwrap();
    assert_ne!(a.state, b.state);
    assert_ne!(a.verifier, b.verifier);
    assert_ne!(a.nonce, b.nonce);
    let first = a.url(&account).unwrap();
    let pairs = first
        .query_pairs()
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(pairs["code_challenge_method"], "S256");
    assert_eq!(pairs["agent_name_hint"], "MagicHands");
    assert_eq!(pairs["client_id"], NEW);
    assert_eq!(
        pairs["redirect_uri"],
        "http://127.0.0.1:12345/auth/callback"
    );
    assert_eq!(
        pairs["code_challenge"],
        B64.encode(digest::digest(&digest::SHA256, a.verifier.as_bytes()))
    );
    assert!(!first.as_str().contains(&a.verifier));
    let path = format!("/auth/callback?state={}&code=test", a.state);
    assert!(a.callback(&path, &account).is_err());
    let path = format!("{path}&client_id=example");
    assert!(b.callback(&path, &account).is_err());
    assert_eq!(a.callback(&path, &account).unwrap().0, "example");
    assert_eq!(
        a.callback(
            &format!("/auth/callback?state={}&error=access_denied", a.state),
            &account
        ),
        Err(DENIED)
    );
    account.client = "other".into();
    assert!(a.callback(&path, &account).is_err());
    account.id_token = "example-hint".into();
    let next = b.url(&account).unwrap();
    assert!(next.as_str().contains("id_token_hint=example-hint"));
    account.sign_out();
    assert!(!a.url(&account).unwrap().as_str().contains("id_token_hint"));
    assert!(!next.as_str().contains("agent_name_hint"));
    assert!(next.as_str().contains("client_id=other"));
}
#[test]
fn validate_identity_before_replacing_any_grant() {
    let v = json!({"iss":ISS,"sub":"person","aud":"app","exp":now()+60,"nonce":"challenge"});
    assert!(claims(&v, "app", Some("challenge"), "person").is_ok());
    for (key, invalid) in [
        ("sub", json!("another")),
        ("iss", json!("other")),
        ("aud", json!("app2")),
        ("exp", json!(now() - 3)),
        ("nonce", json!("other")),
    ] {
        let mut other = v.clone();
        other[key] = invalid;
        assert!(claims(&other, "app", Some("challenge"), "person").is_err());
    }
    assert!(
        verify(
            "bad.invalid.signature",
            &json!({"keys":[]}),
            "app",
            None,
            "person"
        )
        .is_err()
    )
}
#[test]
fn rotate_and_preserve_only_granted_permissions() {
    let old = Account::default();
    let mut response = json!({"access_token":"placeholder","refresh_token":"first","token_type":"Bearer","expires_in":3600,"scope":"openid profile email"});
    let identity = rotated(&response, &old, "example", "person".into(), false).unwrap();
    assert!(!identity.granted());
    assert!(identity.bearer().is_err());
    response["scope"] = json!(PERMISSIONS);
    let start = rotated(&response, &old, "example", "person".into(), false).unwrap();
    assert!(start.granted());
    assert!(rotated(&response, &start, "example", "person".into(), true).is_err());
    response["refresh_token"] = json!("rotated");
    response.as_object_mut().unwrap().remove("scope");
    let mut new = rotated(&response, &start, "example", "person".into(), true).unwrap();
    assert!(new.granted());
    assert_ne!(new.refresh, start.refresh);
    new.expires = now() - 1;
    assert!(new.needs_refresh());
    assert!(new.bearer().is_err());
    new.sign_out();
    assert!(new.refresh.is_empty() && new.access.is_empty());
    assert_eq!(new.client, "example")
}
