/// Which signs IDs may use: see "The signs" in the specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Strict,
    Relaxed,
}

const STRICT: &str = "34689ACEFGHJKMQRUVWXY";
pub(crate) const RELAXED: &str = "34689ABCDEFGHJKMNPQRTUVWXY";

/// The width of every random ID, after the kind, in both sets.
pub const RANDOM_WIDTH: usize = 28;

impl Set {
    pub const fn signs(self) -> &'static str {
        match self {
            Set::Strict => STRICT,
            Set::Relaxed => RELAXED,
        }
    }
    pub(crate) const fn radix(self) -> u128 {
        self.signs().len() as u128
    }
}

/// Writes `text` into `out` with 3, 4 and 8 read as E, A and B.
pub(crate) fn as_letters(text: &[u8], out: &mut [u8]) {
    for (o, &c) in out.iter_mut().zip(text) {
        *o = match c {
            b'3' => b'E',
            b'4' => b'A',
            b'8' => b'B',
            other => other,
        };
    }
}

const MONTHS: [&[u8]; 12] = [
    b"JAN", b"FEB", b"MAR", b"APR", b"MAY", b"JUN", b"JUL", b"AUG", b"SEP", b"OCT", b"NOV", b"DEC",
];

/// A month's short English name followed only by digits, which some spreadsheets turn into a date.
pub(crate) fn looks_like_date(plain: &[u8]) -> bool {
    plain.len() > 3 && MONTHS.contains(&&plain[..3]) && plain[3..].iter().all(u8::is_ascii_digit)
}
