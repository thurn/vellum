//! The words of a counter that says where the countered spell goes.

use super::super::Ctx;
use super::super::filters::zone_name;
use crate::effect::Objects;
use crate::ids::Zone;

impl Ctx {
    /// "Counter target spell. If that spell is countered this way, exile it instead of
    /// putting it into its owner's graveyard." (Or "put it on top of its owner's library
    /// instead of into that player's graveyard.")
    pub(in crate::render) fn counter_into(&mut self, spells: Objects, zone: Zone) -> Vec<String> {
        let counter = self.acts(("counter", "counters"), spells, "");
        let second = match zone {
            Zone::Exile => {
                "if that spell is countered this way, exile it instead of putting it into its \
                 owner's graveyard"
                    .to_owned()
            }
            Zone::Library => {
                "if that spell is countered this way, put it on top of its owner's library \
                 instead of into that player's graveyard"
                    .to_owned()
            }
            Zone::Hand => {
                "if that spell is countered this way, put it into its owner's hand instead of \
                 into that player's graveyard"
                    .to_owned()
            }
            other @ (Zone::Battlefield
            | Zone::Graveyard
            | Zone::Stack
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command) => format!(
                "if that spell is countered this way, put it into its owner's {} instead of \
                 putting it into its owner's graveyard",
                zone_name(other)
            ),
        };
        vec![counter, second]
    }
}
