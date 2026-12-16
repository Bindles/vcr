# vcr

[![CI](https://github.com/Bindles/vcr/actions/workflows/ci.yml/badge.svg)](https://github.com/Bindles/vcr/actions/workflows/ci.yml)

HTTP record and replay for Rust, shaped like the `vcr` gem: named cassettes, request matchers, record modes, one-time replay and header filtering.

**Ports:** the `vcr` gem.

Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

[port-repo]: https://github.com/Bindles/vcr
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/vcr
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/vcr-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports

## Install

Not on crates.io yet. Use a git dependency:

```toml
[dependencies]
vcr = { git = "https://github.com/Bindles/vcr" }
```

The crate has zero runtime dependencies and supports Rust 1.85 or newer.

## Quick start

```rust
use vcr::{Cassette, Matcher, RecordMode, Recorder, Request, Response};

let request = Request::new("GET", "https://example.test/posts");
let response = Response::new(200, "[]");
let mut recorder = Recorder::new(
    Cassette::new("posts"),
    RecordMode::Once,
    vec![Matcher::Method, Matcher::Uri],
);
recorder.record(&request, &response).unwrap();
assert_eq!(recorder.play(&request).unwrap().body, "[]");
assert!(recorder.play(&request).is_err());
```

## API

| Item | Purpose |
|---|---|
| `Request::new(method, uri)` | Create a request with no body or headers. `.body(text)` and `.header(name, value)` set fields. |
| `Request { method, uri, body, headers }` | Public fields; `headers` is a `HashMap<String, String>`. |
| `Response::new(status, body)` | Create a response with no headers. `.header(name, value)` sets a header. |
| `Response { status, body, headers }` | Public response fields. |
| `Cassette::new(name)` | Create an empty named cassette. `len()` and `is_empty()` inspect interactions. |
| `Cassette { name, interactions }` | Public cassette fields; `Interaction { request, response }` stores one pair. |
| `Matcher` | `Method`, `Uri`, `Body` or `Headers`. |
| `RecordMode` | `Once`, `NewEpisodes`, `None` or `All`. |
| `matches(left, right, matchers)` | Free matcher function. An empty matcher slice matches every request. |
| `Recorder::new(cassette, mode, matchers)` | Create a recorder. An empty matcher list defaults to `Method` and `Uri`. |
| `Recorder::filter_header(name)` | Redact a header case-insensitively in existing and future stored interactions. Returns the builder. |
| `Recorder::cassette()` | Borrow the stored cassette. |
| `Recorder::remaining()` | Count stored interactions not yet replayed. |
| `Recorder::play(request)` | Replay the first unused matching interaction and mark it used. |
| `Recorder::record(request, response)` | Store one interaction under the current record mode. |
| `VcrError` | `NoMatch { method, uri }`, `Exhausted`, `RecordingDisabled` or `AlreadyRecorded`. |

## Behaviour notes

- `Method` comparison ignores ASCII case. `Uri` compares exactly. `Body` compares `Option<String>` values exactly, so `None` and `Some("")` differ. `Headers` compares complete header maps exactly, including header-name case.
- `Recorder::new` replaces an empty matcher vector with `[Matcher::Method, Matcher::Uri]`. The free `matches` function does not apply that default: an empty slice matches everything.
- `play` returns the response of the first unused matching interaction and marks it used. It returns clone values, so the stored cassette is unchanged except for the used flag.
- If at least one matching interaction exists but all matching interactions are used, `play` returns `Exhausted`. If no stored interaction matches, it returns `NoMatch` with the incoming method and URI.
- `remaining` counts all stored interactions that have not been replayed, across every request.
- `RecordMode::Once` records only when the cassette starts empty and no recording happened in this recorder. `None` never records. `NewEpisodes` appends every recording. `All` clears earlier interactions, resets used flags, and stores only the new interaction.
- `filter_header(name)` removes matching headers case-insensitively from stored requests and responses, including interactions already present in the cassette when the recorder is built. Incoming request headers with that name are removed before matching. Duplicate filter names are ignored.
- Recording applies header filters before storing the interaction. Calling `.header(name, value)` twice for the same name keeps the last value.
- Default matchers let a request replay when only the body, headers or HTTP method case differs. Add `Body` or `Headers` to the matcher list to compare those fields.

## Errors and edge cases

- `VcrError::NoMatch { method, uri }` displays as `no interaction matches <method> <uri>`.
- `Exhausted` displays as `all matching interactions are used`.
- `RecordingDisabled` displays as `recording is disabled`.
- `AlreadyRecorded` displays as `cassette already has an interaction`.
- Errors implement `Display` and `std::error::Error`. Failed `play` calls do not mark anything used; failed `record` calls leave the cassette unchanged.
- A fresh recorder with an empty cassette has `remaining() == 0` and returns `NoMatch` for every request.
- Recording in `All` mode discards existing interactions only after the mode check passes. `All` always permits a new recording.
- `Recorder::new` with a preloaded cassette marks all stored interactions as unused and sets `recorded_any` true, so `Once` permits replay but rejects new recordings.

## Detailed examples

Record two interactions and replay each once:

```rust
use vcr::{Cassette, Matcher, RecordMode, Recorder, Request, Response, VcrError};

let request = Request::new("GET", "https://example.test/posts");
let mut recorder = Recorder::new(
    Cassette::new("posts"),
    RecordMode::NewEpisodes,
    vec![Matcher::Method, Matcher::Uri],
);
recorder.record(&request, &Response::new(200, "one")).unwrap();
recorder.record(&request, &Response::new(200, "two")).unwrap();
assert_eq!(recorder.remaining(), 2);
assert_eq!(recorder.play(&request).unwrap().body, "one");
assert_eq!(recorder.play(&request).unwrap().body, "two");
assert_eq!(recorder.play(&request), Err(VcrError::Exhausted));
```

Redact credentials from existing and new interactions:

```rust
use vcr::{Cassette, Matcher, RecordMode, Recorder, Request, Response};

let mut recorder = Recorder::new(
    Cassette::new("api"),
    RecordMode::NewEpisodes,
    vec![Matcher::Method, Matcher::Uri, Matcher::Headers],
)
.filter_header("authorization");
let request = Request::new("GET", "https://example.test/me")
    .header("Authorization", "Bearer secret")
    .header("Accept", "application/json");
recorder
    .record(&request, &Response::new(200, "{}").header("Set-Cookie", "sid=1"))
    .unwrap();
assert!(!recorder.cassette().interactions[0].request.headers.contains_key("Authorization"));
let other_token = Request::new("GET", "https://example.test/me")
    .header("authorization", "Bearer another")
    .header("Accept", "application/json");
assert_eq!(recorder.play(&other_token).unwrap().body, "{}");
```

Use body and header matchers:

```rust
use vcr::{matches, Matcher, Request};

let left = Request::new("POST", "https://example.test/posts")
    .body("{\"a\":1}")
    .header("Accept", "application/json");
let right = Request::new("post", "https://example.test/posts")
    .body("{\"a\":1}")
    .header("Accept", "application/json");
assert!(matches(&left, &right, &[Matcher::Method, Matcher::Uri, Matcher::Body, Matcher::Headers]));
```

## Divergences and limits

- No HTTP transport, YAML/JSON cassette files, hooks, `ignore_hosts`, `allow_playback_repeats` or request-body URI matching.
- In-memory only. Serializing a cassette or loading it from disk is the caller's responsibility.
- Header maps compare exact key case for `Matcher::Headers`, while header filtering is case-insensitive.
- No automatic VCR request recording wrapper. Call `record` and `play` from your own transport adapter.
- There is no async API and no retry or timeout behavior.

## Tests

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## License

MIT. See [LICENSE](LICENSE).
