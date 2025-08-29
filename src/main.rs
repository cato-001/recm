use std::ops::Sub;

use num_bigint::BigUint;
use num_integer::{div_mod_floor, sqrt, Integer};
use num_traits::{One, Zero};

mod ecm;

fn main() {
    // println!("{:?}", ecm::factor_primes(BigUint::from(20u8)));

    for index in (2..).filter(|number| is_prime(*number)) {
        println!("{}", index)
    }
}

fn is_prime(number: u128) -> bool {
    match number {
        0 | 1 => false,
        number => (2..sqrt(number))
            .find(|index| number % index == 0)
            .is_none(),
    }
}
