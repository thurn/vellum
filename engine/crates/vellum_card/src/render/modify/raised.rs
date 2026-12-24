//! The wording of a static ability that raises power alone by a count.

use super::super::Ctx;
use crate::continuous::PtSigns;
use crate::effect::Amount;

impl Ctx {
    /// "+1/+0 for each basic Island you control", "+2/+0 for each Equipment attached to it": a
    /// static ability that raises power alone by a count. Oracle text says "+X/+0, where X is"
    /// of the same change made until end of turn, and of a lowered one.
    pub(in crate::render) fn static_power_for_each(
        &mut self,
        power: Amount,
        toughness: Amount,
        signs: PtSigns,
    ) -> Option<String> {
        if signs != PtSigns::Plus || toughness != Amount::Fixed(0) {
            return None;
        }
        let (n, objects) = if let Amount::Count(objects) = power {
            (1, objects)
        } else if let Amount::Times(n, &Amount::Count(objects)) = power {
            (n, objects)
        } else {
            return None;
        };
        Some(format!(
            "+{n}/+0 for each {}",
            self.one_of_counted(*objects)
        ))
    }
}
