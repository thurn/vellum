//! A cost paid with creatures of some total power that no keyword names.

use super::Ctx;

impl Ctx {
    /// "Tap any number of untapped creatures you control other than this creature with total power 10
    /// or greater".
    pub(super) fn total_power(&mut self, verb: &str, nouns: &str, other: bool, n: u8) -> String {
        let other = if other {
            format!(" other than {}", self.this_word())
        } else {
            String::new()
        };
        format!("{verb} any number of untapped {nouns}{other} with total power {n} or greater")
    }
}
