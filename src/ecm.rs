use std::ops::{Div, Mul};

use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::{One, Zero};

pub(crate) struct FactorPrimes {
    number: BigUint,
    index: BigUint,
}

impl Iterator for FactorPrimes {
    type Item = BigUint;

    fn next(&mut self) -> Option<Self::Item> {
        if self.number.is_zero() {
            None
        } else if self.number.is_one() {
            None
        } else if self.number.is_even() {
            self.number /= 2;
            BigUint
        }
    }
}

pub(crate) fn factor_primes(number: BigUint) -> (BigUint, BigUint) {
    if number == BigUint::zero() {
        return (BigUint::zero(), BigUint::zero());
    } else if number == BigUint::one() {
        return (BigUint::one(), BigUint::one());
    } else {
        let low_primes = get_low_primes_for_number(number);
        for prime in low_primes {
            if number.mod_floor(&prime) == BigUint::zero() {
                (prime.into(), number.div(&prime));
            }
        }
        let prime = BigUint::one();
        let inverse = number.div(&prime);
        (prime, inverse)
    }
}

fn get_low_primes_for_number(number: BigUint) -> Vec<BigUint> {
    let bound = get_low_prime_bound(number);
    get_primes_below(bound)
}

fn get_low_prime_bound(number: BigUint) -> u16 {
    if number <= BigUint::from(3 as u8) {
        100
    } else {
        let complexity = modular_inversion_multiplication_complexity(number);
        complexity.pow(2).mul(10).into()
    }
}

fn modular_inversion_multiplication_complexity(number: BigUint) -> u8 {
    // number.ilog().pow(42).nth_root(100).mul(1.4)
    todo!()
}

fn get_primes_below(bound: u16) -> Vec<BigUint> {
    let primes = vec![
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89,
        97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181,
        191, 193, 197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281,
        283, 293, 307, 311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373, 379, 383, 389, 397,
        401, 409, 419, 421, 431, 433, 439, 443, 449, 457, 461, 463, 467, 479, 487, 491, 499, 503,
        509, 521, 523, 541, 547, 557, 563, 569, 571, 577, 587, 593, 599, 601, 607, 613, 617, 619,
        631, 641, 643, 647, 653, 659, 661, 673, 677, 683, 691, 701, 709, 719, 727, 733, 739, 743,
        751, 757, 761, 769, 773, 787, 797, 809, 811,
    ];
    primes
        .iter()
        .filter(|&p| *p < bound)
        .map(ToOwned::to_owned)
        .map(Into::into)
        .collect()
}
