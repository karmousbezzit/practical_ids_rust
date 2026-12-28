#![no_std]
#![doc = include_str!("../README.md")]

mod blocklists;
#[cfg(feature = "shuffled")]
mod ff1;
mod signs;

use core::fmt;

pub use signs::{RANDOM_WIDTH, Set};

/// The longest an ID may be after its kind, so that an ID fits in a few bytes and can be copied.
pub const MAX_WIDTH: usize = 32;
const DEFAULT_WIDTH: usize = 5;
// FF1 needs at least a million values (NIST SP 800-38G Rev. 1 draft): 21^5 is the first width above it.
const SHUFFLED_MIN_WIDTH: usize = 5;
const LONGEST_SINGLE_GROUP: usize = 10;
const SMALLEST_GROUP: usize = 4;
const LARGEST_GROUP: usize = 7;
const MAX_KIND: usize = 3;

/// How the IDs of a kind are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    InOrder,
    Shuffled,
    Random,
}

/// Everything that defines one kind. Built with `Settings::new("CA")` and its setters, all `const`.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    kind: &'static str,
    set: Set,
    order: Order,
    width: usize,
    blocked: bool,
    languages: Option<&'static [&'static str]>,
    added: &'static [&'static str],
}

impl Settings {
    pub const fn new(kind: &'static str) -> Self {
        Settings {
            kind,
            set: Set::Strict,
            order: Order::InOrder,
            width: DEFAULT_WIDTH,
            blocked: true,
            languages: None,
            added: &[],
        }
    }
    pub const fn strict(mut self) -> Self {
        self.set = Set::Strict;
        self
    }
    pub const fn relaxed(mut self) -> Self {
        self.set = Set::Relaxed;
        self
    }
    pub const fn in_order(mut self) -> Self {
        self.order = Order::InOrder;
        self
    }
    pub const fn shuffled(mut self) -> Self {
        self.order = Order::Shuffled;
        self
    }
    /// Random IDs always have `RANDOM_WIDTH` signs after the kind.
    pub const fn random(mut self) -> Self {
        self.order = Order::Random;
        self.width = RANDOM_WIDTH;
        self
    }
    pub const fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }
    /// Only these block lists, by language code.
    pub const fn languages(mut self, languages: &'static [&'static str]) -> Self {
        self.languages = Some(languages);
        self
    }
    /// Words to block on top of the lists, in capitals.
    pub const fn block_words(mut self, words: &'static [&'static str]) -> Self {
        self.added = words;
        self
    }
    pub const fn without_blocklists(mut self) -> Self {
        self.blocked = false;
        self
    }

    pub const fn kind(&self) -> &'static str {
        self.kind
    }
    pub const fn order(&self) -> Order {
        self.order
    }
    pub const fn signs(&self) -> &'static str {
        self.set.signs()
    }
    pub const fn width_after_kind(&self) -> usize {
        self.width
    }

    /// Panics with the reason when the settings break the specification. Run by `kinds!` at compile time.
    pub const fn check(&self) {
        check_kind(self.kind, self.set.signs());
        let w = self.width;
        if w == 0 || w > MAX_WIDTH {
            panic!("the width is 1 to 32 signs");
        }
        if matches!(self.order, Order::Random) && w != RANDOM_WIDTH {
            panic!("random IDs have 28 signs after the kind");
        }
        if matches!(self.order, Order::Shuffled) && w < SHUFFLED_MIN_WIDTH {
            panic!("shuffled IDs need 5 signs or more after the kind");
        }
        if group_size(w) == 0 {
            panic!("this width can't be written in equal groups of 4 to 7 signs");
        }
        if !matches!(self.order, Order::Random) && count(self.set.radix(), self.order, w) == 0 {
            panic!("this width is too large for a counter");
        }
        if let Some(languages) = self.languages {
            let mut i = 0;
            while i < languages.len() {
                if blocklist(languages[i]).is_none() {
                    panic!("there is no block list for one of these languages");
                }
                i += 1;
            }
        }
    }
}

const fn check_kind(kind: &str, signs: &str) {
    let k = kind.as_bytes();
    if k.len() < 2 || k.len() > MAX_KIND {
        panic!("a kind is two or three signs");
    }
    if !k[0].is_ascii_uppercase() {
        panic!("a kind starts with a capital letter");
    }
    let mut i = 0;
    while i < k.len() {
        if !contains(signs.as_bytes(), k[i]) {
            panic!("a sign of this kind is not in its set");
        }
        i += 1;
    }
}

/// Panics when two kinds are the same, or one begins another. Run by `kinds!` at compile time.
pub const fn check_kinds(kinds: &[&str]) {
    let mut i = 0;
    while i < kinds.len() {
        check_kind(kinds[i], signs::RELAXED);
        let mut j = i + 1;
        while j < kinds.len() {
            if starts_with(kinds[i].as_bytes(), kinds[j].as_bytes())
                || starts_with(kinds[j].as_bytes(), kinds[i].as_bytes())
            {
                panic!("two kinds are the same, or one begins the other");
            }
            j += 1;
        }
        i += 1;
    }
}

const fn starts_with(text: &[u8], start: &[u8]) -> bool {
    if start.len() > text.len() {
        return false;
    }
    let mut i = 0;
    while i < start.len() {
        if text[i] != start[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn contains(bytes: &[u8], b: u8) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b {
            return true;
        }
        i += 1;
    }
    false
}

const fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && starts_with(a.as_bytes(), b.as_bytes())
}

const fn blocklist(language: &str) -> Option<&'static [&'static str]> {
    let mut i = 0;
    while i < blocklists::BLOCKLISTS.len() {
        if same(blocklists::BLOCKLISTS[i].0, language) {
            return Some(blocklists::BLOCKLISTS[i].1);
        }
        i += 1;
    }
    None
}

/// The fewest equal groups of 4 to 7 signs, or 0 when the width has none.
const fn group_size(width: usize) -> usize {
    if width <= LONGEST_SINGLE_GROUP {
        return width;
    }
    let mut groups = 2;
    while groups * SMALLEST_GROUP <= width {
        if width % groups == 0 && width / groups <= LARGEST_GROUP {
            return width / groups;
        }
        groups += 1;
    }
    0
}

/// How many IDs a counter can give, or 0 when it doesn't fit in a u128.
const fn count(radix: u128, order: Order, width: usize) -> u128 {
    let all = match radix.checked_pow(width as u32) {
        Some(n) => n,
        None => return 0,
    };
    match order {
        Order::Shuffled => all,
        _ => all - all / radix,
    }
}

/// The signs after the kind. Only this crate makes one, so only `read` and the ways of making can give an ID.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Body {
    signs: [u8; MAX_WIDTH],
    len: u8,
}

impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(core::str::from_utf8(self.as_bytes()).map_err(|_| fmt::Error)?)
    }
}

impl Body {
    fn new(signs: &[u8]) -> Self {
        let mut out = [0; MAX_WIDTH];
        out[..signs.len()].copy_from_slice(signs);
        Body {
            signs: out,
            len: signs.len() as u8,
        }
    }
    fn as_bytes(&self) -> &[u8] {
        &self.signs[..self.len as usize]
    }
}

/// Why a text is not an ID of this kind. It never says which other kind the text could be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    NotThisKind {
        kind: &'static str,
    },
    Sign {
        kind: &'static str,
        sign: char,
    },
    Width {
        kind: &'static str,
        expected: usize,
        found: usize,
    },
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            ReadError::NotThisKind { kind } => write!(f, "this is not a {kind} ID"),
            ReadError::Sign { kind, sign } => {
                write!(f, "the sign {sign} is never part of a {kind} ID")
            }
            ReadError::Width {
                kind,
                expected,
                found,
            } => write!(
                f,
                "a {kind} ID has {expected} signs after {kind}, this one has {found}"
            ),
        }
    }
}

impl core::error::Error for ReadError {}

/// Why no ID could be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeError {
    /// The counter gave 0: it starts at 1.
    CounterStart,
    /// All IDs of the kind are used.
    UsedUp { kind: &'static str, count: u128 },
    /// This way of making doesn't fit the kind's order.
    WrongOrder { kind: &'static str, order: Order },
}

impl fmt::Display for MakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            MakeError::CounterStart => write!(f, "the counter starts at 1"),
            MakeError::UsedUp { kind, count } => {
                write!(f, "all {count} IDs of the kind {kind} are used")
            }
            MakeError::WrongOrder { kind, order } => {
                write!(f, "the IDs of the kind {kind} are made {order:?}")
            }
        }
    }
}

impl core::error::Error for MakeError {}

/// Reads a text as an ID of these settings. Called through each type's `read`.
pub fn read(settings: &Settings, text: &str) -> Result<Body, ReadError> {
    let kind = settings.kind;
    let mut body = [0u8; MAX_WIDTH];
    let mut seen = 0;
    for c in text
        .trim()
        .chars()
        .filter(|&c| c != '_')
        .map(|c| c.to_ascii_uppercase())
    {
        if seen < kind.len() {
            if c as u32 != kind.as_bytes()[seen] as u32 {
                return Err(ReadError::NotThisKind { kind });
            }
        } else {
            if !settings.signs().contains(c) {
                return Err(ReadError::Sign { kind, sign: c });
            }
            if let Some(slot) = body.get_mut(seen - kind.len()) {
                *slot = c as u8;
            }
        }
        seen += 1;
    }
    if seen < kind.len() {
        return Err(ReadError::NotThisKind { kind });
    }
    let found = seen - kind.len();
    if found != settings.width {
        return Err(ReadError::Width {
            kind,
            expected: settings.width,
            found,
        });
    }
    Ok(Body::new(&body[..found]))
}

/// Writes an ID: the kind, then the signs in equal groups, parted by underscores.
pub fn write(settings: &Settings, body: &Body, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(settings.kind)?;
    for group in body.as_bytes().chunks(group_size(settings.width)) {
        f.write_str("_")?;
        f.write_str(core::str::from_utf8(group).map_err(|_| fmt::Error)?)?;
    }
    Ok(())
}

/// An ID's text, for `Display`: `display(&settings, &body).to_string()`.
pub fn display<'a>(settings: &'a Settings, body: &'a Body) -> impl fmt::Display + 'a {
    struct Shown<'a>(&'a Settings, &'a Body);
    impl fmt::Display for Shown<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write(self.0, self.1, f)
        }
    }
    Shown(settings, body)
}

/// Makes an ID in order from the counter's numbers, asking again when one is blocked.
pub fn make_in_order(
    settings: &Settings,
    mut next: impl FnMut() -> u64,
) -> Result<Body, MakeError> {
    expect_order(settings, Order::InOrder)?;
    let radix = settings.set.radix();
    let first = radix.pow(settings.width as u32 - 1);
    loop {
        let place = place(settings, next())?;
        let body = from_value(settings, first + place);
        if !is_blocked(settings, &body) {
            return Ok(body);
        }
    }
}

/// Makes a shuffled ID from the counter's numbers, asking again when one is blocked.
#[cfg(feature = "shuffled")]
pub fn make_shuffled(
    settings: &Settings,
    key: &[u8; 32],
    mut next: impl FnMut() -> u64,
) -> Result<Body, MakeError> {
    expect_order(settings, Order::Shuffled)?;
    let cipher = ff1::Ff1::new(key);
    let signs = settings.signs().as_bytes();
    loop {
        let place = place(settings, next())?;
        let plain = from_value(settings, place);
        let mut digits = [0u8; MAX_WIDTH];
        for (d, s) in digits.iter_mut().zip(plain.as_bytes()) {
            *d = signs.iter().position(|x| x == s).unwrap_or(0) as u8;
        }
        let digits = &mut digits[..settings.width];
        cipher.encrypt(signs.len() as u32, settings.kind.as_bytes(), digits);
        let mut out = [0u8; MAX_WIDTH];
        for (o, &d) in out.iter_mut().zip(digits.iter()) {
            *o = signs[d as usize];
        }
        let body = Body::new(&out[..settings.width]);
        if !is_blocked(settings, &body) {
            return Ok(body);
        }
    }
}

/// Bytes asked for each round by `random_from`: twice the width.
pub const RANDOM_ROUND_BYTES: usize = 2 * RANDOM_WIDTH;

/// Makes a random ID from the caller's bytes. `fill(round, buffer)` must fill the buffer
/// (`RANDOM_ROUND_BYTES` long) for rounds 0, 1, 2... The same bytes for the same rounds always give
/// the same ID, blocked words included: a byte too large for an even choice of sign is dropped, and
/// an ID that holds a blocked word is dropped, and both only ask for the next round.
pub fn random_from(
    settings: &Settings,
    mut fill: impl FnMut(u32, &mut [u8]),
) -> Result<Body, MakeError> {
    expect_order(settings, Order::Random)?;
    let signs = settings.signs().as_bytes();
    // Bytes from the last whole multiple of the radix upwards are dropped, so every sign is equally likely.
    let limit = 256 - 256 % signs.len();
    let mut round = 0;
    let mut buffer = [0u8; RANDOM_ROUND_BYTES];
    loop {
        let mut out = [0u8; RANDOM_WIDTH];
        let mut len = 0;
        while len < RANDOM_WIDTH {
            fill(round, &mut buffer);
            round += 1;
            for &b in &buffer {
                if (b as usize) < limit && len < RANDOM_WIDTH {
                    out[len] = signs[b as usize % signs.len()];
                    len += 1;
                }
            }
        }
        let body = Body::new(&out);
        if !is_blocked(settings, &body) {
            return Ok(body);
        }
    }
}

fn expect_order(settings: &Settings, order: Order) -> Result<(), MakeError> {
    if settings.order == order {
        Ok(())
    } else {
        Err(MakeError::WrongOrder {
            kind: settings.kind,
            order: settings.order,
        })
    }
}

fn place(settings: &Settings, number: u64) -> Result<u128, MakeError> {
    let place = (number as u128)
        .checked_sub(1)
        .ok_or(MakeError::CounterStart)?;
    let count = count(settings.set.radix(), settings.order, settings.width);
    if place >= count {
        return Err(MakeError::UsedUp {
            kind: settings.kind,
            count,
        });
    }
    Ok(place)
}

fn from_value(settings: &Settings, mut value: u128) -> Body {
    let signs = settings.signs().as_bytes();
    let radix = signs.len() as u128;
    let mut out = [0u8; MAX_WIDTH];
    for i in (0..settings.width).rev() {
        out[i] = signs[(value % radix) as usize];
        value /= radix;
    }
    Body::new(&out[..settings.width])
}

fn is_blocked(settings: &Settings, body: &Body) -> bool {
    let mut plain = [0u8; MAX_KIND + MAX_WIDTH];
    let kind = settings.kind.as_bytes();
    let len = kind.len() + body.len as usize;
    plain[..kind.len()].copy_from_slice(kind);
    plain[kind.len()..len].copy_from_slice(body.as_bytes());
    let plain = &plain[..len];
    if settings.set == Set::Strict && signs::looks_like_date(plain) {
        return true;
    }
    if !settings.blocked {
        return false;
    }
    let mut letters = [0u8; MAX_KIND + MAX_WIDTH];
    signs::as_letters(plain, &mut letters);
    let letters = &letters[..len];
    let listed = blocklists::BLOCKLISTS
        .iter()
        .filter(|(language, _)| {
            settings
                .languages
                .is_none_or(|chosen| chosen.contains(language))
        })
        .flat_map(|(_, words)| words.iter());
    listed
        .chain(settings.added.iter())
        .any(|word| holds(letters, word))
}

fn holds(letters: &[u8], word: &str) -> bool {
    let word = word.as_bytes();
    if word.is_empty() || word.len() > letters.len() {
        return false;
    }
    let mut upper = [0u8; MAX_KIND + MAX_WIDTH];
    for (u, b) in upper.iter_mut().zip(word) {
        *u = b.to_ascii_uppercase();
    }
    let mut wanted = [0u8; MAX_KIND + MAX_WIDTH];
    signs::as_letters(&upper[..word.len()], &mut wanted);
    let wanted = &wanted[..word.len()];
    letters.windows(wanted.len()).any(|w| w == wanted)
}

/// Defines one type for each kind, all in one place, and refuses at compile time two kinds that are
/// the same or that begin alike. Each type is `pub` or `pub(...)`.
///
/// ```
/// practical_ids::kinds! {
///     pub BookmarkId = practical_ids::Settings::new("BM").relaxed().random();
///     pub CaseId = practical_ids::Settings::new("CA");
///     retired "FX";
/// }
/// let id = CaseId::read("ca_43333").unwrap();
/// assert_eq!(id.to_string(), "CA_43333");
/// ```
///
/// ```compile_fail
/// practical_ids::kinds! {
///     pub CaseId = practical_ids::Settings::new("CA");
///     pub CarId = practical_ids::Settings::new("CA");
/// }
/// ```
///
/// ```compile_fail
/// practical_ids::kinds! {
///     pub CaseId = practical_ids::Settings::new("CA");
///     pub CashId = practical_ids::Settings::new("CA3");
/// }
/// ```
///
/// ```compile_fail
/// practical_ids::kinds! {
///     pub LabelId = practical_ids::Settings::new("LB");
/// }
/// ```
///
/// ```compile_fail
/// practical_ids::kinds! {
///     pub CaseId = practical_ids::Settings::new("CA");
///     pub LabelId = practical_ids::Settings::new("MK");
/// }
/// let case = CaseId::read("CA_43333").unwrap();
/// let label: LabelId = case;
/// ```
#[macro_export]
macro_rules! kinds {
    ( $( pub $( ( $( $scope:tt )+ ) )? $name:ident = $settings:expr ; )+ $( retired $( $old:literal ),+ ; )? ) => {
        $(
            #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub $( ( $( $scope )+ ) )? struct $name($crate::Body);

            impl $name {
                pub const SETTINGS: $crate::Settings = $settings;
                pub const KIND: &'static str = Self::SETTINGS.kind();

                pub fn read(text: &str) -> ::core::result::Result<Self, $crate::ReadError> {
                    $crate::read(&Self::SETTINGS, text).map($name)
                }

                /// For the kinds made in order: `next` gives the counter's next number, from 1.
                pub fn make(next: impl FnMut() -> u64) -> ::core::result::Result<Self, $crate::MakeError> {
                    $crate::make_in_order(&Self::SETTINGS, next).map($name)
                }

                /// For random kinds: see `practical_ids::random_from`.
                pub fn random_from(fill: impl FnMut(u32, &mut [u8])) -> ::core::result::Result<Self, $crate::MakeError> {
                    $crate::random_from(&Self::SETTINGS, fill).map($name)
                }
            }

            $crate::__shuffled!($name);
            $crate::__serde!($name);

            impl ::core::fmt::Display for $name {
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    $crate::write(&Self::SETTINGS, &self.0, f)
                }
            }

            impl ::core::fmt::Debug for $name {
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::core::write!(f, "{}({})", ::core::stringify!($name), self)
                }
            }

            impl ::core::str::FromStr for $name {
                type Err = $crate::ReadError;
                fn from_str(text: &str) -> ::core::result::Result<Self, Self::Err> {
                    Self::read(text)
                }
            }
        )+

        const _: () = {
            $( $name::SETTINGS.check(); )+
            $crate::check_kinds(&[ $( $name::KIND, )+ $( $( $old, )+ )? ]);
        };
    };
}

#[cfg(feature = "shuffled")]
#[doc(hidden)]
#[macro_export]
macro_rules! __shuffled {
    ($name:ident) => {
        impl $name {
            /// For shuffled kinds: `key` is 32 bytes that never change, `next` gives the counter's next number, from 1.
            pub fn make_shuffled(
                key: &[u8; 32],
                next: impl FnMut() -> u64,
            ) -> ::core::result::Result<Self, $crate::MakeError> {
                $crate::make_shuffled(&Self::SETTINGS, key, next).map($name)
            }
        }
    };
}

#[cfg(not(feature = "shuffled"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __shuffled {
    ($name:ident) => {};
}

#[cfg(feature = "serde")]
#[doc(hidden)]
pub use serde as __serde_crate;

#[cfg(feature = "serde")]
#[doc(hidden)]
#[macro_export]
macro_rules! __serde {
    ($name:ident) => {
        impl $crate::__serde_crate::Serialize for $name {
            fn serialize<S: $crate::__serde_crate::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }

        impl<'de> $crate::__serde_crate::Deserialize<'de> for $name {
            fn deserialize<D: $crate::__serde_crate::Deserializer<'de>>(
                deserializer: D,
            ) -> ::core::result::Result<Self, D::Error> {
                struct Visit;
                impl<'de> $crate::__serde_crate::de::Visitor<'de> for Visit {
                    type Value = $name;
                    fn expecting(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        ::core::write!(f, "a {} ID", $name::KIND)
                    }
                    fn visit_str<E: $crate::__serde_crate::de::Error>(
                        self,
                        text: &str,
                    ) -> ::core::result::Result<$name, E> {
                        $name::read(text).map_err(E::custom)
                    }
                }
                deserializer.deserialize_str(Visit)
            }
        }
    };
}

#[cfg(not(feature = "serde"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __serde {
    ($name:ident) => {};
}
