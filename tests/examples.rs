//! The specification's examples, which every implementation must pass.

use practical_ids::{Body, Order, Settings, display, make_in_order, read};
use serde::Deserialize;

#[derive(Deserialize)]
struct Examples {
    read: Vec<Example>,
    make: Vec<Example>,
}

#[derive(Deserialize)]
struct Example {
    kind: String,
    set: String,
    width: usize,
    order: String,
    key: Option<String>,
    text: Option<String>,
    number: Option<u64>,
    id: Option<String>,
    error: Option<String>,
    skipped: Option<String>,
    because: Option<String>,
}

impl Example {
    fn settings(&self) -> Settings {
        let s = Settings::new(self.kind.clone().leak());
        let s = if self.set == "relaxed" {
            s.relaxed()
        } else {
            s.strict()
        };
        let s = match self.order.as_str() {
            "random" => s.random(),
            "shuffled" => s.shuffled().width(self.width),
            _ => s.in_order().width(self.width),
        };
        s.check();
        s
    }

    fn key(&self) -> [u8; 32] {
        let hex = self.key.as_deref().expect("shuffled examples have a key");
        core::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
    }
}

fn examples() -> Examples {
    serde_json::from_str(include_str!("examples.json")).unwrap()
}

fn text(settings: &Settings, body: &Body) -> String {
    display(settings, body).to_string()
}

fn reason(error: practical_ids::ReadError) -> &'static str {
    match error {
        practical_ids::ReadError::NotThisKind { .. } => "not this kind",
        practical_ids::ReadError::Sign { .. } => "sign",
        practical_ids::ReadError::Width { .. } => "width",
    }
}

#[test]
fn reading() {
    for e in examples().read {
        let s = e.settings();
        let got = read(&s, e.text.as_deref().unwrap());
        match (&e.id, &e.error) {
            (Some(id), _) => assert_eq!(text(&s, &got.unwrap()), *id, "{:?}", e.text),
            (_, Some(error)) => assert_eq!(reason(got.unwrap_err()), error, "{:?}", e.text),
            _ => panic!("an example gives an id or an error"),
        }
    }
}

fn make(e: &Example, first: u64) -> (Result<Body, practical_ids::MakeError>, u64) {
    let s = e.settings();
    let mut next = first;
    let counter = || {
        next += 1;
        next - 1
    };
    let made = match s.order() {
        Order::InOrder => make_in_order(&s, counter),
        #[cfg(feature = "shuffled")]
        Order::Shuffled => practical_ids::make_shuffled(&s, &e.key(), counter),
        _ => unreachable!("only made from a counter here"),
    };
    (made, next - first)
}

#[test]
fn making() {
    for e in examples().make {
        if e.order == "shuffled" && !cfg!(feature = "shuffled") {
            continue;
        }
        let s = e.settings();
        let number = e.number.unwrap();
        let (made, asked) = make(&e, number);
        if let Some(id) = &e.id {
            assert_eq!(text(&s, &made.unwrap()), *id, "number {number}");
            assert_eq!(asked, 1, "number {number}");
        } else if let Some(skipped) = &e.skipped {
            assert!(asked > 1, "{skipped} is skipped");
            assert_ne!(text(&s, &made.unwrap()), *skipped);
            if e.because.as_deref() != Some("date") {
                let s = e.settings().without_blocklists();
                let first = || number;
                let body = match s.order() {
                    Order::InOrder => make_in_order(&s, first).unwrap(),
                    #[cfg(feature = "shuffled")]
                    Order::Shuffled => practical_ids::make_shuffled(&s, &e.key(), first).unwrap(),
                    _ => unreachable!(),
                };
                assert_eq!(text(&s, &body), *skipped);
            }
        } else {
            assert_eq!(e.error.as_deref(), Some("used up"));
            assert!(
                matches!(made, Err(practical_ids::MakeError::UsedUp { .. })),
                "number {number}"
            );
        }
    }
}
