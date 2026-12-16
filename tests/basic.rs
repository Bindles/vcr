use vcr::{matches, Cassette, Matcher, RecordMode, Recorder, Request, Response, VcrError};

#[test]
fn records_once_and_replays_each_interaction_once() {
    let request = Request::new("GET", "https://example.test/posts");
    let first = Response::new(200, "[1]").header("Content-Type", "application/json");
    let mut recorder = Recorder::new(
        Cassette::new("posts"),
        RecordMode::Once,
        vec![Matcher::Method, Matcher::Uri],
    );
    assert!(recorder.cassette().is_empty());
    recorder.record(&request, &first).unwrap();
    assert_eq!(recorder.cassette().len(), 1);
    assert_eq!(recorder.remaining(), 1);
    assert_eq!(
        recorder.record(&request, &first),
        Err(VcrError::AlreadyRecorded)
    );
    assert_eq!(recorder.play(&request).unwrap(), first);
    assert_eq!(recorder.remaining(), 0);
    assert_eq!(recorder.play(&request), Err(VcrError::Exhausted));
    let other = Request::new("GET", "https://example.test/other");
    assert_eq!(
        recorder.play(&other),
        Err(VcrError::NoMatch {
            method: "GET".to_string(),
            uri: "https://example.test/other".to_string(),
        })
    );
}

#[test]
fn record_modes_control_new_interactions() {
    let request = Request::new("GET", "https://example.test/a");
    let response = Response::new(200, "ok");
    let mut disabled = Recorder::new(Cassette::new("c"), RecordMode::None, Vec::new());
    assert_eq!(
        disabled.record(&request, &response),
        Err(VcrError::RecordingDisabled)
    );
    let mut once = Recorder::new(Cassette::new("c"), RecordMode::Once, Vec::new());
    once.record(&request, &response).unwrap();
    assert_eq!(
        once.record(&request, &response),
        Err(VcrError::AlreadyRecorded)
    );
    let mut new_episodes = Recorder::new(Cassette::new("c"), RecordMode::NewEpisodes, Vec::new());
    new_episodes.record(&request, &response).unwrap();
    new_episodes
        .record(&request, &Response::new(201, "two"))
        .unwrap();
    assert_eq!(new_episodes.cassette().len(), 2);
    assert_eq!(new_episodes.play(&request).unwrap().status, 200);
    assert_eq!(new_episodes.play(&request).unwrap().status, 201);
    let mut all = Recorder::new(Cassette::new("c"), RecordMode::All, Vec::new());
    all.record(&request, &response).unwrap();
    all.record(&request, &Response::new(202, "replacement"))
        .unwrap();
    assert_eq!(all.cassette().len(), 1);
    assert_eq!(all.play(&request).unwrap().body, "replacement");
}

#[test]
fn matchers_and_header_filters_apply() {
    let left = Request::new("get", "https://example.test/a")
        .body("x")
        .header("Accept", "text/plain");
    let right = Request::new("GET", "https://example.test/a")
        .body("x")
        .header("Accept", "text/plain");
    assert!(matches(
        &left,
        &right,
        &[
            Matcher::Method,
            Matcher::Uri,
            Matcher::Body,
            Matcher::Headers
        ]
    ));
    let other_body = Request::new("GET", "https://example.test/a").body("y");
    assert!(!matches(&left, &other_body, &[Matcher::Body]));
    assert!(matches(
        &left,
        &other_body,
        &[Matcher::Method, Matcher::Uri]
    ));
    assert!(!matches(&left, &other_body, &[Matcher::Headers]));
    let request = Request::new("POST", "https://example.test/a")
        .header("Authorization", "Bearer secret")
        .header("Accept", "application/json");
    let response = Response::new(200, "ok")
        .header("Set-Cookie", "sid=1")
        .header("X-Ok", "yes");
    let mut recorder = Recorder::new(
        Cassette::new("filtered"),
        RecordMode::Once,
        vec![Matcher::Method, Matcher::Uri, Matcher::Headers],
    )
    .filter_header("authorization")
    .filter_header("set-cookie");
    recorder.record(&request, &response).unwrap();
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
    assert_eq!(recorder.play(&request).unwrap().body, "ok");
}
