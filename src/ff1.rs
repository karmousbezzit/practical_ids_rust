//! FF1 from NIST SP 800-38G, with AES-256, for the short inputs of Practical IDs.

use aes::Aes256;
use aes::cipher::{BlockEncrypt, KeyInit, generic_array::GenericArray};

pub(crate) struct Ff1 {
    aes: Aes256,
}

impl Ff1 {
    pub(crate) fn new(key: &[u8; 32]) -> Self {
        Ff1 {
            aes: Aes256::new(GenericArray::from_slice(key)),
        }
    }

    /// CBC-MAC with a zero IV over whole blocks.
    fn prf(&self, data: &[u8]) -> [u8; 16] {
        let mut y = [0u8; 16];
        for block in data.chunks(16) {
            for (a, b) in y.iter_mut().zip(block) {
                *a ^= b;
            }
            let mut g = GenericArray::from(y);
            self.aes.encrypt_block(&mut g);
            y = g.into();
        }
        y
    }

    /// Encrypts `digits` in place. Inputs here are short enough that one AES block covers each round's number.
    pub(crate) fn encrypt(&self, radix: u32, tweak: &[u8], digits: &mut [u8]) {
        let n = digits.len();
        let u = n / 2;
        let v = n - u;
        let bits = 128 - ((radix as u128).pow(v as u32) - 1).leading_zeros() as usize;
        let b = bits.div_ceil(8);
        let d = 4 * b.div_ceil(4) + 4;
        assert!(d <= 16, "the ID is too long for this FF1");
        let t = tweak.len();
        let mut p = [1, 2, 1, 0, 0, 0, 10, u as u8, 0, 0, 0, 0, 0, 0, 0, 0];
        p[3..6].copy_from_slice(&radix.to_be_bytes()[1..]);
        p[8..12].copy_from_slice(&(n as u32).to_be_bytes());
        p[12..16].copy_from_slice(&(t as u32).to_be_bytes());
        let pad = (16 - (t + b + 1) % 16) % 16;
        let q_len = t + pad + 1 + b;
        let mut data = [0u8; 16 + 64];
        assert!(
            16 + q_len <= data.len(),
            "the kind is too long for this FF1"
        );
        let (mut a, mut bb) = ([0u8; 32], [0u8; 32]);
        a[..u].copy_from_slice(&digits[..u]);
        bb[..v].copy_from_slice(&digits[u..]);
        let (mut a_len, mut b_len) = (u, v);
        for i in 0..10u8 {
            data.fill(0);
            data[..16].copy_from_slice(&p);
            data[16..16 + t].copy_from_slice(tweak);
            data[16 + q_len - b - 1] = i;
            let num_b = num(&bb[..b_len], radix);
            data[16 + q_len - b..16 + q_len].copy_from_slice(&num_b.to_be_bytes()[16 - b..]);
            let r = self.prf(&data[..16 + q_len]);
            let mut y = 0u128;
            for &byte in &r[..d] {
                y = (y << 8) | byte as u128;
            }
            let m = if i % 2 == 0 { u } else { v };
            let modulus = (radix as u128).pow(m as u32);
            let c = (num(&a[..a_len], radix) % modulus + y % modulus) % modulus;
            a = bb;
            a_len = b_len;
            set_digits(&mut bb[..m], c, radix);
            b_len = m;
        }
        digits[..a_len].copy_from_slice(&a[..a_len]);
        digits[a_len..].copy_from_slice(&bb[..b_len]);
    }
}

fn num(digits: &[u8], radix: u32) -> u128 {
    digits.iter().fold(0, |x, &d| x * radix as u128 + d as u128)
}

fn set_digits(out: &mut [u8], mut x: u128, radix: u32) {
    for d in out.iter_mut().rev() {
        *d = (x % radix as u128) as u8;
        x /= radix as u128;
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::Ff1;
    use std::{string::String, vec::Vec};

    // Samples 7, 8 and 9 of NIST's FF1 examples, the ones with AES-256 (csrc.nist.gov, "FF1samples.pdf").
    const KEY: &str = "2B7E151628AED2A6ABF7158809CF4F3CEF4359D8D580AA4F7F036D6F04FC6A94";
    const DIGITS: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

    fn bytes(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    fn run(radix: u32, tweak: &str, plain: &str) -> String {
        let key: [u8; 32] = bytes(KEY).try_into().unwrap();
        let mut digits: Vec<u8> = plain
            .chars()
            .map(|c| DIGITS.find(c).unwrap() as u8)
            .collect();
        Ff1::new(&key).encrypt(radix, &bytes(tweak), &mut digits);
        digits
            .iter()
            .map(|&d| DIGITS.as_bytes()[d as usize] as char)
            .collect()
    }

    #[test]
    fn nist_sample_7() {
        assert_eq!(run(10, "", "0123456789"), "6657667009");
    }

    #[test]
    fn nist_sample_8() {
        assert_eq!(run(10, "39383736353433323130", "0123456789"), "1001623463");
    }

    #[test]
    fn nist_sample_9() {
        assert_eq!(
            run(36, "3737373770717273373737", "0123456789abcdefghi"),
            "xs8a0azh2avyalyzuwd"
        );
    }
}
