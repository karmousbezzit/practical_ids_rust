# Practical IDs for Rust

A library for [Practical IDs](https://github.com/karmousbezzit/practical_ids), version 0.08 of the specification: IDs such as `CA_8RF3K` that people can read, copy and type without mistakes, and that code can't mix up.

It is `no_std`, needs no allocator and draws no random bytes of its own, so it builds for `wasm32-unknown-unknown` as it is. Reading and random IDs add about 6 KB to an optimised WebAssembly file, block lists included.

## Install

```toml
[dependencies]
practical_ids = { git = "https://github.com/karmousbezzit/practical_ids_rust", rev = "<commit>" }
```

| Feature | Adds |
|---|---|
| `shuffled` | Shuffled IDs (FF1 with AES-256), with the `aes` crate |
| `serde` | Saving an ID as its text, and refusing another kind's text when loading |

## Use

All the types of a program are defined in one `kinds!`. Two kinds that are the same, or that begin alike, don't compile, and neither do settings that break the specification:

```rust
use practical_ids::{Settings, kinds};

kinds! {
    pub CaseId = Settings::new("CA");
    pub BookmarkId = Settings::new("BM").relaxed().random();
    pub(crate) LongId = Settings::new("GR").relaxed().width(12);
    retired "FX";
}

let case = CaseId::read("ca_43334").unwrap();
assert_eq!(case.to_string(), "CA_43334");
assert!(CaseId::read("CU_43334").is_err()); // this is not a CA ID

let next = CaseId::make(|| 1).unwrap(); // the counter's next number, from 1
assert_eq!(next.to_string(), "CA_43333");

let bookmark = BookmarkId::random_from(|round, bytes| {
    // Fill `bytes` from a secure random source, or from a hash of `round` and anything else
    // that must always give the same ID.
    bytes.fill(round as u8);
})
.unwrap();
assert_eq!(bookmark.to_string().len(), 34);
```

## Settings

| Setter | Default | Meaning |
|---|---|---|
| `Settings::new(kind)` | | two or three signs: a letter, then letters or digits of the set |
| `.strict()`, `.relaxed()` | strict | the set of signs |
| `.in_order()`, `.shuffled()`, `.random()` | in order | how IDs are made. Random IDs always have 28 signs |
| `.width(n)` | 5 | signs after the kind, up to 32, in equal groups when more than 10. At least 5 when shuffled |
| `.languages(&["en", "fr"])` | all | only these block lists |
| `.block_words(&["WORD"])` | none | more words to block |
| `.without_blocklists()` | | no block lists. Strict still skips IDs that look like dates |

## Functions of each type

| Function | What it does |
|---|---|
| `read(text)`, `text.parse()` | Gives an ID, or a `ReadError`: not this kind, a sign that isn't allowed, or the wrong width. It never names another kind |
| `make(next)` | In-order kinds. `next` gives the counter's next number, from 1. It is asked again when an ID holds a blocked word |
| `make_shuffled(&key, next)` | Shuffled kinds, with the `shuffled` feature. The key is 32 bytes that never change |
| `random_from(fill)` | Random kinds: see below |
| `KIND`, `SETTINGS` | The kind, such as `"CA"`, and its settings |
| `Display`, `Debug`, `Clone`, `Copy`, `Eq`, `Ord`, `Hash` | As expected. The text is the only way out of an ID |

## Random IDs from your bytes

`random_from(fill)` calls `fill(round, buffer)` for rounds 0, 1, 2 and so on, each time with a buffer of `RANDOM_ROUND_BYTES` (56) bytes. **The same bytes for the same rounds always give the same ID**, on every device:

- A byte that is too large for an even choice of sign is dropped: from 252 up in strict, from 234 up in relaxed. When a round runs out, the next round is asked for.
- An ID that holds a blocked word is dropped, and the next round is asked for. No new random bytes are needed: the answer depends only on the bytes.

Nearly always only round 0 is used. A later version of the block lists can give a different ID for the same bytes, so keep an ID once it is made.

## Tests

```sh
cargo test --all-features
```

`tests/examples.json` is a copy of the [specification's examples](https://github.com/karmousbezzit/practical_ids/blob/main/examples.json), which every implementation must pass. FF1 is also checked against NIST's own examples, and `cargo test` checks that double kinds don't compile.

## Licence

[MIT](LICENSE), by Houssem Lamti. The block lists in `src/blocklists.rs` come from the specification, which picked them from two collections: see `src/LICENSE-LDNOOBW` (CC BY 4.0) and `src/LICENSE-cuss` (MIT).
