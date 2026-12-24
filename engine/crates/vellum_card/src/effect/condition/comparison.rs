//! How a condition compares two amounts.

use crate::effect::{Amount, Condition};

/// How one [`Amount`] is held against another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Comparison {
    /// "N or more", "at least", "greater than or equal to".
    AtLeast,
    /// "N or fewer", "N or less", "at most".
    AtMost,
    /// "Exactly", "equal to".
    Equal,
    /// "More than", "greater than".
    MoreThan,
    /// "Fewer than", "less than".
    LessThan,
    /// "A prime number of": the left amount is prime, a whole number above 1 that only 1 and
    /// itself divide, whatever its size. The right amount is not read, and
    /// [`crate::Condition::prime`] writes it as 0. Numbers in the game are integers
    /// ([CR 107.1](https://yawgatog.com/resources/magic-rules/#R1071)): "The only numbers the
    /// Magic game uses are integers."
    Prime,
}

/// Whether `n` is prime, by trial division up to its square root. 0, 1 and negative numbers
/// are not.
const fn is_prime(n: i64) -> bool {
    if n < 4 {
        return n > 1;
    }
    if n % 2 == 0 {
        return false;
    }
    let mut divisor = 3;
    while divisor <= n / divisor {
        if n % divisor == 0 {
            return false;
        }
        divisor += 2;
    }
    true
}

impl Comparison {
    /// Whether `left` is this to `right`: 3 is [`Comparison::AtLeast`] 2. The amounts are as
    /// wide as any the game counts, a life total among them.
    #[inline]
    pub const fn holds(self, left: i32, right: i32) -> bool {
        self.holds_wide(left as i64, right as i64)
    }

    /// Compares evaluated quantities that can exceed a signed 32-bit integer.
    #[inline]
    pub const fn holds_wide(self, left: i64, right: i64) -> bool {
        match self {
            Comparison::AtLeast => left >= right,
            Comparison::AtMost => left <= right,
            Comparison::Equal => left == right,
            Comparison::MoreThan => left > right,
            Comparison::LessThan => left < right,
            Comparison::Prime => is_prime(left),
        }
    }
}

impl Condition {
    /// "[Amount] is a prime number" ([`Comparison::Prime`]): "you control a prime number of
    /// lands".
    pub const fn prime(amount: Amount) -> Condition {
        Condition::Compare(amount, Comparison::Prime, Amount::Fixed(0))
    }
}

#[cfg(test)]
mod tests {
    use super::Comparison;

    #[test]
    fn primes_have_no_upper_bound_of_their_own() {
        let primes: Vec<i64> = (-3..40)
            .filter(|&n| Comparison::Prime.holds_wide(n, 0))
            .collect();
        assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37]);
        assert!(Comparison::Prime.holds_wide(2_147_483_647, 0));
        assert!(!Comparison::Prime.holds_wide(2_147_483_647 * 2_147_483_647, 0));
    }
}
