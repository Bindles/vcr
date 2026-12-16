use std::collections::HashMap;
use vcr::{
    matches, Cassette, Interaction, Matcher, RecordMode, Recorder, Request, Response, VcrError,
};

#[test]
fn filter_header_redacts_existing_cassette_request_and_response() {
    let stored_request = Request::new("GET", "https://example.test/a")
        .header("Authorization", "Bearer old")
        .header("Accept", "application/json");
    let stored_response = Response::new(200, "ok")
        .header("Set-Cookie", "sid=old")
        .header("X-Ok", "yes");
    let mut cassette = Cassette::new("preloaded");
    cassette.interactions.push(Interaction {
        request: stored_request,
        response: stored_response,
    });
    let mut recorder = Recorder::new(
        cassette,
        RecordMode::Once,
        vec![Matcher::Method, Matcher::Uri, Matcher::Headers],
    )
    .filter_header("authorization")
    .filter_header("set-cookie");
    let stored = &recorder.cassette().interactions[0];
    assert!(!stored.request.headers.contains_key("Authorization"));
    assert_eq!(
        stored.request.headers.get("Accept").map(String::as_str),
        Some("application/json")
    );
    assert!(!stored.response.headers.contains_key("Set-Cookie"));
    assert_eq!(
        stored.response.headers.get("X-Ok").map(String::as_str),
        Some("yes")
    );
    let incoming = Request::new("GET", "https://example.test/a")
        .header("authorization", "Bearer new")
        .header("Accept", "application/json");
    let response = recorder.play(&incoming).unwrap();
    assert_eq!(response.body, "ok");
    assert!(!response.headers.contains_key("Set-Cookie"));
}

#[test]
fn filter_header_matches_names_case_insensitively() {
    let request = Request::new("POST", "https://example.test/a")
        .header("X-Api-Key", "secret")
        .header("ACCEPT", "text/plain");
    let response = Response::new(201, "created").header("x-api-key", "echo");
    let mut recorder = Recorder::new(
        Cassette::new("c"),
        RecordMode::NewEpisodes,
        vec![Matcher::Method, Matcher::Uri, Matcher::Headers],
    )
    .filter_header("x-api-key")
    .filter_header("X-API-KEY");
    recorder.record(&request, &response).unwrap();
    let stored = &recorder.cassette().interactions[0];
    assert!(!stored
        .request
        .headers
        .keys()
        .any(|k| k.eq_ignore_ascii_case("x-api-key")));
    assert!(!stored
        .response
        .headers
        .keys()
        .any(|k| k.eq_ignore_ascii_case("x-api-key")));
    assert_eq!(stored.request.headers.len(), 1);
    let incoming = Request::new("POST", "https://example.test/a")
        .header("x-api-key", "different")
        .header("ACCEPT", "text/plain");
    assert_eq!(recorder.play(&incoming).unwrap().body, "created");
}

#[test]
fn empty_matcher_list_matches_any_request() {
    let left = Request::new("GET", "https://example.test/a")
        .body("one")
        .header("Accept", "text/plain");
    let right = Request::new("DELETE", "https://example.test/b")
        .body("two")
        .header("Accept", "application/json");
    assert!(matches(&left, &right, &[]));
}

#[test]
fn recorder_default_matchers_ignore_body_headers_and_method_case() {
    let stored = Request::new("GET", "https://example.test/a")
        .body("old")
        .header("X-Test", "1");
    let mut recorder = Recorder::new(Cassette::new("c"), RecordMode::Once, Vec::new());
    recorder.record(&stored, &Response::new(200, "ok")).unwrap();
    let incoming = Request::new("get", "https://example.test/a")
        .body("new")
        .header("X-Test", "2");
    assert_eq!(recorder.play(&incoming).unwrap().body, "ok");
    let different_uri = Request::new("GET", "https://example.test/b");
    assert_eq!(
        recorder.play(&different_uri),
        Err(VcrError::NoMatch {
            method: "GET".to_string(),
            uri: "https://example.test/b".to_string(),
        })
    );
}

#[test]
fn once_mode_accepts_an_existing_cassette_for_replay_only() {
    let mut cassette = Cassette::new("existing");
    cassette.interactions.push(Interaction {
        request: Request::new("GET", "https://example.test/a"),
        response: Response::new(200, "old"),
    });
    let mut recorder = Recorder::new(cassette, RecordMode::Once, Vec::new());
    assert_eq!(recorder.remaining(), 1);
    assert_eq!(
        recorder.record(
            &Request::new("GET", "https://example.test/b"),
            &Response::new(200, "new")
        ),
        Err(VcrError::AlreadyRecorded)
    );
    assert_eq!(
        recorder
            .play(&Request::new("GET", "https://example.test/a"))
            .unwrap()
            .body,
        "old"
    );
    assert_eq!(recorder.cassette().len(), 1);
}

#[test]
fn all_mode_clears_used_interactions_and_remaining_count() {
    let request = Request::new("GET", "https://example.test/a");
    let mut recorder = Recorder::new(
        Cassette::new("c"),
        RecordMode::NewEpisodes,
        vec![Matcher::Method, Matcher::Uri],
    );
    recorder
        .record(&request, &Response::new(200, "one"))
        .unwrap();
    recorder
        .record(&request, &Response::new(200, "two"))
        .unwrap();
    assert_eq!(recorder.remaining(), 2);
    assert_eq!(recorder.play(&request).unwrap().body, "one");
    assert_eq!(recorder.remaining(), 1);
    let mut replaced = Recorder::new(recorder.cassette().clone(), RecordMode::All, Vec::new());
    replaced
        .record(&request, &Response::new(200, "three"))
        .unwrap();
    assert_eq!(replaced.cassette().len(), 1);
    assert_eq!(replaced.remaining(), 1);
    assert_eq!(replaced.play(&request).unwrap().body, "three");
    assert_eq!(replaced.remaining(), 0);
    assert_eq!(replaced.play(&request), Err(VcrError::Exhausted));
}

#[test]
fn new_episodes_replays_old_interactions_then_new_ones() {
    let request = Request::new("GET", "https://example.test/a");
    let mut recorder = Recorder::new(
        Cassette::new("c"),
        RecordMode::NewEpisodes,
        vec![Matcher::Method, Matcher::Uri],
    );
    recorder
        .record(&request, &Response::new(200, "one"))
        .unwrap();
    recorder
        .record(&request, &Response::new(200, "two"))
        .unwrap();
    assert_eq!(recorder.play(&request).unwrap().body, "one");
    recorder
        .record(&request, &Response::new(200, "three"))
        .unwrap();
    assert_eq!(recorder.cassette().len(), 3);
    assert_eq!(recorder.remaining(), 2);
    assert_eq!(recorder.play(&request).unwrap().body, "two");
    assert_eq!(recorder.play(&request).unwrap().body, "three");
    assert_eq!(recorder.play(&request), Err(VcrError::Exhausted));
}

#[test]
fn exhausted_only_reports_after_a_used_match_exists() {
    let request = Request::new("post", "https://example.test/a");
    let response = Response::new(201, "made");
    let mut recorder = Recorder::new(
        Cassette::new("c"),
        RecordMode::NewEpisodes,
        vec![Matcher::Method, Matcher::Uri],
    );
    recorder.record(&request, &response).unwrap();
    let unknown = Request::new("POST", "https://example.test/missing");
    assert_eq!(
        recorder.play(&unknown),
        Err(VcrError::NoMatch {
            method: "POST".to_string(),
            uri: "https://example.test/missing".to_string(),
        })
    );
    assert_eq!(recorder.remaining(), 1);
    let other_method = Request::new("DELETE", "https://example.test/a");
    assert_eq!(
        recorder.play(&other_method),
        Err(VcrError::NoMatch {
            method: "DELETE".to_string(),
            uri: "https://example.test/a".to_string(),
        })
    );
    assert_eq!(recorder.play(&request).unwrap().body, "made");
    assert_eq!(
        recorder.play(&Request::new("POST", "https://example.test/a")),
        Err(VcrError::Exhausted)
    );
}

#[test]
fn each_matcher_checks_only_its_own_field() {
    let base = Request::new("GET", "https://example.test/a")
        .body("x")
        .header("Accept", "text/plain");
    let other_method = Request::new("POST", "https://example.test/a")
        .body("x")
        .header("Accept", "text/plain");
    let other_uri = Request::new("GET", "https://example.test/b")
        .body("x")
        .header("Accept", "text/plain");
    let other_body = Request::new("GET", "https://example.test/a")
        .body("y")
        .header("Accept", "text/plain");
    let no_body = Request::new("GET", "https://example.test/a").header("Accept", "text/plain");
    let other_headers = Request::new("GET", "https://example.test/a")
        .body("x")
        .header("accept", "text/plain");
    assert!(!matches(&base, &other_method, &[Matcher::Method]));
    assert!(matches(
        &base,
        &other_method,
        &[Matcher::Uri, Matcher::Body]
    ));
    assert!(!matches(&base, &other_uri, &[Matcher::Uri]));
    assert!(matches(&base, &other_uri, &[Matcher::Method]));
    assert!(!matches(&base, &other_body, &[Matcher::Body]));
    assert!(!matches(&base, &no_body, &[Matcher::Body]));
    assert!(!matches(&base, &other_headers, &[Matcher::Headers]));
    assert!(matches(
        &base,
        &other_headers,
        &[Matcher::Method, Matcher::Uri, Matcher::Body]
    ));
}

#[test]
fn request_and_response_builders_replace_headers_and_default_empty() {
    let request = Request::new("GET", "https://example.test/a");
    assert_eq!(request.body, None);
    assert!(request.headers.is_empty());
    let request = request
        .header("X-Test", "one")
        .header("X-Test", "two")
        .body("body");
    assert_eq!(request.body.as_deref(), Some("body"));
    assert_eq!(request.headers.len(), 1);
    assert_eq!(
        request.headers.get("X-Test").map(String::as_str),
        Some("two")
    );
    let response = Response::new(204, "");
    assert_eq!(response.status, 204);
    assert!(response.headers.is_empty());
    let response = response.header("A", "1").header("A", "2");
    assert_eq!(response.headers.len(), 1);
    assert_eq!(response.headers.get("A").map(String::as_str), Some("2"));
    let cassette = Cassette::default();
    assert_eq!(cassette.name, "");
    assert!(cassette.is_empty());
    assert_eq!(cassette.len(), 0);
    assert_eq!(Request::default().headers, HashMap::new());
}

#[test]
fn filtered_headers_never_leak_through_record_then_play() {
    let request = Request::new("GET", "https://example.test/secret")
        .header("Authorization", "Bearer token")
        .header("Accept", "application/json");
    let response = Response::new(200, "safe").header("Set-Cookie", "session=abc");
    let mut recorder = Recorder::new(
        Cassette::new("c"),
        RecordMode::NewEpisodes,
        vec![Matcher::Method, Matcher::Uri, Matcher::Headers],
    )
    .filter_header("Authorization")
    .filter_header("set-cookie");
    recorder.record(&request, &response).unwrap();
    let played = recorder.play(&request).unwrap();
    assert_eq!(played.body, "safe");
    assert!(played.headers.is_empty());
    let stored = &recorder.cassette().interactions[0];
    assert!(!stored.request.headers.contains_key("Authorization"));
    assert_eq!(
        stored.request.headers.get("Accept").map(String::as_str),
        Some("application/json")
    );
}

#[test]
fn error_display_and_std_error_impl_are_stable() {
    let errors = [
        (
            VcrError::NoMatch {
                method: "GET".to_string(),
                uri: "https://example.test/a".to_string(),
            },
            "no interaction matches GET https://example.test/a",
        ),
        (VcrError::Exhausted, "all matching interactions are used"),
        (VcrError::RecordingDisabled, "recording is disabled"),
        (
            VcrError::AlreadyRecorded,
            "cassette already has an interaction",
        ),
    ];
    for (error, message) in errors {
        assert_eq!(error.to_string(), message);
    }
    fn assert_error<T: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<VcrError>();
}
