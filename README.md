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

Not on crates.io yet. Use a path dependency:

Zero dependencies.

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

- `Request::new(method, uri)` with `.body` and `.header`; `Response::new(status, body)` with `.header`.
- `Cassette::new(name)`, `len`, `is_empty`; `Interaction { request, response }`.
- `Matcher`: `Method`, `Uri`, `Body`, `Headers`; `matches(left, right, matchers)`.
- `RecordMode`: `Once`, `NewEpisodes`, `None`, `All`.
- `Recorder::new(cassette, mode, matchers)`, `filter_header`, `cassette`, `remaining`, `play`, `record`.
- `VcrError`: `NoMatch { method, uri }`, `Exhausted`, `RecordingDisabled`, `AlreadyRecorded`.

## Behaviour notes

- `play` returns the response of the first unused matching interaction and marks it used. If all matches are used it returns `Exhausted`; with no match it returns `NoMatch`.
- An empty matcher list defaults to `Method` and `Uri`. `Method` comparison ignores case; `Headers` compares the full header map.
- `Once` records only when the cassette is empty; `None` never records; `NewEpisodes` appends; `All` clears earlier interactions before each new record.
- `filter_header(name)` removes that header (case-insensitive) from stored requests and responses and from incoming request headers during matching.

## Divergences and limits

- No HTTP transport, YAML/JSON cassette files, hooks, ignore_hosts, allow_playback_repeats or request-body URI matching.
- In-memory only. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## License

MIT. See [LICENSE](LICENSE).
