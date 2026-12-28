//! Random IDs made from the caller's bytes.

use practical_ids::{RANDOM_ROUND_BYTES, Settings, kinds};

kinds! {
    pub BookmarkId = Settings::new("BM").relaxed().random();
    pub KeyId = Settings::new("KY").random();
    pub WordId = Settings::new("WD").relaxed().random().languages(&[]).block_words(&["WDAAAA"]);
}

/// A byte source that depends only on the seed and the round, as a hash of an old ID would.
fn source(seed: u8, rounds: &mut Vec<u32>) -> impl FnMut(u32, &mut [u8]) + '_ {
    move |round, buf| {
        rounds.push(round);
        let mut state = (seed as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)
            ^ (round as u64 + 1).wrapping_mul(0xC2B2AE3D27D4EB4F);
        for b in buf.iter_mut() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *b = (state >> 24) as u8;
        }
    }
}

#[test]
fn the_same_bytes_give_the_same_id() {
    for seed in 0..=255u8 {
        let a = BookmarkId::random_from(source(seed, &mut vec![])).unwrap();
        let b = BookmarkId::random_from(source(seed, &mut vec![])).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_string(), b.to_string());
    }
}

#[test]
fn different_bytes_give_different_ids() {
    let ids: std::collections::HashSet<_> = (0..=255u8)
        .map(|s| BookmarkId::random_from(source(s, &mut vec![])).unwrap())
        .collect();
    assert_eq!(ids.len(), 256);
}

#[test]
fn rounds_are_asked_in_order_and_each_is_one_buffer_long() {
    let mut sizes = vec![];
    let mut rounds = vec![];
    BookmarkId::random_from(|round, buf| {
        rounds.push(round);
        sizes.push(buf.len());
        buf.fill(0);
    })
    .unwrap();
    assert_eq!(rounds, [0]);
    assert_eq!(sizes, [RANDOM_ROUND_BYTES]);
    assert_eq!(RANDOM_ROUND_BYTES, 56);
}

#[test]
fn bytes_too_large_for_an_even_choice_are_dropped() {
    // 26 signs: 234 is the last whole multiple of 26 below 256, so bytes 234 to 255 are dropped.
    let mut rounds = vec![];
    let id = BookmarkId::random_from(|round, buf| {
        rounds.push(round);
        buf.fill(if round == 0 { 250 } else { 1 });
        if round == 0 {
            buf[0] = 0;
        }
    })
    .unwrap();
    assert_eq!(rounds, [0, 1]);
    assert_eq!(id.to_string(), "BM_3444444_4444444_4444444_4444444");
}

#[test]
fn a_blocked_id_is_dropped_for_the_next_round() {
    // All zeros gives WD + 28 times 3, which reads WDEEE...; the word WDAAAA needs A or 4 after WD.
    let mut rounds = vec![];
    let id = WordId::random_from(|round, buf| {
        rounds.push(round);
        buf.fill(if round == 0 { 1 } else { 0 });
    })
    .unwrap();
    assert_eq!(
        rounds,
        [0, 1],
        "round 0 gives WD_4444..., which holds WDAAAA"
    );
    assert_eq!(id.to_string(), "WD_3333333_3333333_3333333_3333333");
}

#[test]
fn a_blocked_id_from_the_lists_is_also_skipped_the_same_way() {
    // Round 0 spells KY + CUM... from the strict signs C (6), U (15) and M (13), so it is blocked.
    let signs = "34689ACEFGHJKMQRUVWXY";
    let spell = |text: &str| {
        text.chars()
            .map(|c| signs.find(c).unwrap() as u8)
            .collect::<Vec<_>>()
    };
    let blocked = spell("CUM3333333333333333333333333");
    for _ in 0..2 {
        let mut rounds = vec![];
        let id = KeyId::random_from(|round, buf| {
            rounds.push(round);
            buf.fill(0);
            if round == 0 {
                buf[..28].copy_from_slice(&blocked);
            }
        })
        .unwrap();
        assert_eq!(rounds, [0, 1]);
        assert_eq!(id.to_string(), "KY_3333333_3333333_3333333_3333333");
    }
}

#[test]
fn random_ids_are_spread_evenly_over_the_signs() {
    let mut counts = std::collections::HashMap::new();
    let mut state = 0x9E3779B97F4A7C15u64;
    for _ in 0..2000 {
        let id = KeyId::random_from(|_, buf| {
            for b in buf.iter_mut() {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *b = state as u8;
            }
        })
        .unwrap();
        for c in id.to_string()[3..].chars().filter(|&c| c != '_') {
            *counts.entry(c).or_insert(0) += 1;
        }
    }
    assert_eq!(counts.len(), 21);
    for (sign, n) in counts {
        assert!(
            (2300..3050).contains(&n),
            "{sign} came {n} times, about 2667 expected"
        );
    }
}

#[test]
fn random_ids_read_back() {
    let id = KeyId::random_from(source(7, &mut vec![])).unwrap();
    assert_eq!(KeyId::read(&id.to_string()), Ok(id));
    assert_eq!(
        KeyId::read(&id.to_string().to_lowercase().replace('_', "")),
        Ok(id)
    );
}
