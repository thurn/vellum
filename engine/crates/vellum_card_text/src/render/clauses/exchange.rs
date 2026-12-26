//! "Exchange control of two target creatures."

use super::super::Ctx;
use super::super::words::plural;
use crate::effect::Objects;

impl Ctx {
    /// "Exchange control of [one] and [the other]" (CR 701.12b). Two targets of one kind, the
    /// second of which only has to differ from the first, are "two target creatures".
    pub(in crate::render) fn exchange_control(
        &mut self,
        first: Objects,
        second: Objects,
    ) -> String {
        // One operand twice names both permanents: "two target permanents".
        if first == second {
            return format!("exchange control of {}", self.objects(first));
        }
        let (first, second) = (self.objects(first), self.objects(second));
        if let Some(noun) = first.strip_prefix("target ")
            && !noun.contains(' ')
            && second.strip_prefix("another ") == Some(first.as_str())
        {
            return format!("exchange control of two target {}", plural(noun));
        }
        format!("exchange control of {first} and {second}")
    }
}
