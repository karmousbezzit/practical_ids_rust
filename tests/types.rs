//! Types, reading, writing and making.

use practical_ids::{MakeError, Order, ReadError, Settings, kinds};
use std::collections::{BTreeSet, HashSet};

kinds! {
    pub CaseId = Settings::new("CA");
    pub CustomerId = Settings::new("CU");
    pub LongId = Settings::new("GR").relaxed().width(12);
    pub TinyId = Settings::new("XY").width(1).without_blocklists();
    pub FrenchId = Settings::new("FR").languages(&["fr"]);
    pub TokenId = Settings::new("TK").relaxed().random();
    retired "FX", "QQ3";
}

fn counting_from(first: u64) -> (impl FnMut() -> u64, std::rc::Rc<std::cell::Cell<u64>>) {
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = asked.clone();
    let mut next = first;
    (
        move || {
            seen.set(seen.get() + 1);
            next += 1;
            next - 1
        },
        asked,
    )
}

#[test]
fn reading_takes_any_case_and_underscores() {
    for text in [
        "CA_8RF3K",
        "ca_8rf3k",
        "CA8RF3K",
        " CA_8RF_3K ",
        "\tca8rf3k\n",
    ] {
        assert_eq!(
            CaseId::read(text).unwrap().to_string(),
            "CA_8RF3K",
            "{text:?}"
        );
    }
}

#[test]
fn reading_says_why_and_never_names_another_kind() {
    assert_eq!(
        CaseId::read("CU_8RF3K"),
        Err(ReadError::NotThisKind { kind: "CA" })
    );
    assert_eq!(
        CaseId::read("CU_8RF3K").unwrap_err().to_string(),
        "this is not a CA ID"
    );
    assert_eq!(CaseId::read(""), Err(ReadError::NotThisKind { kind: "CA" }));
    assert_eq!(
        CaseId::read("C"),
        Err(ReadError::NotThisKind { kind: "CA" })
    );
    assert_eq!(
        CaseId::read("ÇA_8RF3K"),
        Err(ReadError::NotThisKind { kind: "CA" })
    );
    assert_eq!(
        CaseId::read("CA_8RF3N"),
        Err(ReadError::Sign {
            kind: "CA",
            sign: 'N'
        })
    );
    assert_eq!(
        CaseId::read("CA-8RF3K"),
        Err(ReadError::Sign {
            kind: "CA",
            sign: '-'
        })
    );
    assert_eq!(
        CaseId::read("CA_8RF3É"),
        Err(ReadError::Sign {
            kind: "CA",
            sign: 'É'
        })
    );
    assert_eq!(
        CaseId::read("CA_8RF3"),
        Err(ReadError::Width {
            kind: "CA",
            expected: 5,
            found: 4
        })
    );
    assert_eq!(
        CaseId::read("CA_8RF3K".repeat(9).as_str()),
        Err(ReadError::Width {
            kind: "CA",
            expected: 5,
            found: 61
        })
    );
    assert_eq!(
        CaseId::read(&format!("CA{}", "3".repeat(40))),
        Err(ReadError::Width {
            kind: "CA",
            expected: 5,
            found: 40
        })
    );
    assert_eq!(
        CaseId::read("CA_8RF3KK").unwrap_err().to_string(),
        "a CA ID has 5 signs after CA, this one has 6"
    );
}

#[test]
fn each_kind_is_its_own_type() {
    let case = CaseId::read("CA_8RF3K").unwrap();
    let customer = CustomerId::read("CU_8RF3K").unwrap();
    assert_eq!(case.to_string()[3..], customer.to_string()[3..]);
    assert_eq!(CaseId::KIND, "CA");
    assert_eq!(CustomerId::SETTINGS.order(), Order::InOrder);
}

#[test]
fn ids_compare_hash_and_print() {
    let a = CaseId::read("CA_43333").unwrap();
    let b = CaseId::read("ca43334").unwrap();
    assert!(a < b);
    assert_eq!(a, CaseId::read("CA43333").unwrap());
    assert_eq!(HashSet::from([a, b, a]).len(), 2);
    assert_eq!(BTreeSet::from([b, a]).into_iter().next(), Some(a));
    assert_eq!(format!("{a:?}"), "CaseId(CA_43333)");
    assert_eq!("ca_43333".parse::<CaseId>(), Ok(a));
}

#[test]
fn long_ids_are_written_in_equal_groups() {
    let id = LongId::make(|| 1).unwrap();
    assert_eq!(id.to_string(), "GR_433333_333333");
    assert_eq!(LongId::read("gr433333333333").unwrap(), id);
}

#[test]
fn ids_in_order_follow_the_counter() {
    assert_eq!(CaseId::make(|| 1).unwrap().to_string(), "CA_43333");
    assert_eq!(CaseId::make(|| 2).unwrap().to_string(), "CA_43334");
    assert_eq!(CaseId::make(|| 22).unwrap().to_string(), "CA_43343");
    assert_eq!(CaseId::make(|| 0), Err(MakeError::CounterStart));
}

#[test]
fn a_blocked_id_uses_up_its_number() {
    let (next, asked) = counting_from(2996);
    assert_eq!(CaseId::make(next).unwrap().to_string(), "CA_43CUQ");
    assert_eq!(asked.get(), 2, "CA_43CUM holds CUM");
}

#[test]
fn the_block_lists_can_be_narrowed() {
    let (next, asked) = counting_from(2996);
    assert_eq!(FrenchId::make(next).unwrap().to_string(), "FR_43CUM");
    assert_eq!(asked.get(), 1, "CUM is not on the French list");
}

#[test]
fn strict_skips_ids_that_look_like_dates() {
    kinds! { pub AugId = Settings::new("AU"); }
    let (next, asked) = counting_from(1_555_849);
    assert_eq!(AugId::make(next).unwrap().to_string(), "AU_G333A");
    assert_eq!(asked.get(), 6);
}

#[test]
fn a_kind_runs_out() {
    assert_eq!(TinyId::make(|| 20).unwrap().to_string(), "XY_Y");
    assert_eq!(
        TinyId::make(|| 21),
        Err(MakeError::UsedUp {
            kind: "XY",
            count: 20
        })
    );
    assert_eq!(
        TinyId::make(|| 21).unwrap_err().to_string(),
        "all 20 IDs of the kind XY are used"
    );
}

#[test]
fn each_way_fits_only_its_kinds() {
    assert_eq!(
        TokenId::make(|| 1),
        Err(MakeError::WrongOrder {
            kind: "TK",
            order: Order::Random
        })
    );
    assert_eq!(
        CaseId::random_from(|_, b| b.fill(0)),
        Err(MakeError::WrongOrder {
            kind: "CA",
            order: Order::InOrder
        })
    );
}

#[test]
fn settings_that_break_the_specification_are_refused() {
    let refused = [
        Settings::new("LB"),
        Settings::new("C"),
        Settings::new("CAFE"),
        Settings::new("3A"),
        Settings::new("ca"),
        Settings::new("CN"),
        Settings::new("CA").width(0),
        Settings::new("CA").width(11),
        Settings::new("CA").width(13),
        Settings::new("CA").width(33),
        Settings::new("CA").random().width(26),
        Settings::new("CA").shuffled().width(4),
        Settings::new("CA").relaxed().width(28),
        Settings::new("CA").languages(&["xx"]),
    ];
    for settings in refused {
        assert!(
            std::panic::catch_unwind(|| settings.check()).is_err(),
            "{settings:?}"
        );
    }
    Settings::new("CN").relaxed().check();
    Settings::new("CA").width(28).check();
}

#[test]
fn kinds_may_not_repeat_or_begin_alike() {
    for kinds in [
        &["CA", "CA"][..],
        &["CA", "CA3"],
        &["CA3", "CA"],
        &["FX", "CU", "FX"],
    ] {
        assert!(
            std::panic::catch_unwind(|| practical_ids::check_kinds(kinds)).is_err(),
            "{kinds:?}"
        );
    }
    practical_ids::check_kinds(&["CA", "CA3".get(..2).map(|_| "CE").unwrap(), "C3A"]);
}

#[cfg(feature = "serde")]
#[test]
fn serde_saves_the_text_and_refuses_another_kind() {
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
    struct Saved {
        case: CaseId,
    }
    let saved = Saved {
        case: CaseId::read("CA_8RF3K").unwrap(),
    };
    let json = serde_json::to_string(&saved).unwrap();
    assert_eq!(json, r#"{"case":"CA_8RF3K"}"#);
    assert_eq!(serde_json::from_str::<Saved>(&json).unwrap(), saved);
    assert_eq!(
        serde_json::from_str::<Saved>(r#"{"case":"ca8rf3k"}"#).unwrap(),
        saved
    );
    let wrong = serde_json::from_str::<Saved>(r#"{"case":"CU_8RF3K"}"#).unwrap_err();
    assert!(wrong.to_string().contains("this is not a CA ID"), "{wrong}");
    assert!(serde_json::from_str::<Saved>(r#"{"case":5}"#).is_err());
}

#[cfg(feature = "shuffled")]
#[test]
fn shuffled_ids_never_repeat_and_depend_on_key_and_kind() {
    kinds! {
        pub ShuffledId = Settings::new("HU").relaxed().shuffled().without_blocklists();
        pub OtherId = Settings::new("HE").relaxed().shuffled().without_blocklists();
    }
    let key = [7u8; 32];
    let mut seen = HashSet::new();
    for n in 1..=3000u64 {
        assert!(
            seen.insert(
                ShuffledId::make_shuffled(&key, || n).unwrap().to_string()[3..].to_string()
            )
        );
    }
    let a = ShuffledId::make_shuffled(&key, || 1).unwrap().to_string();
    let b = ShuffledId::make_shuffled(&[8u8; 32], || 1)
        .unwrap()
        .to_string();
    let c = OtherId::make_shuffled(&key, || 1).unwrap().to_string();
    assert_ne!(a[3..], b[3..]);
    assert_ne!(a[3..], c[3..]);
    assert_eq!(
        ShuffledId::make(|| 1),
        Err(MakeError::WrongOrder {
            kind: "HU",
            order: Order::Shuffled
        })
    );
}
