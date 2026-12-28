//! The words of a counter that says where the countered spell goes.

use super::super::Ctx;
use super::super::filters::zone_name;
use crate::characteristics::Types;
use crate::continuous::Duration;
use crate::effect::{CastTerms, Condition, Effect, Objects, Players};
use crate::filter::Filter;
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

    /// "Counter target spell. If a permanent spell is countered this way, exile it instead of
    /// putting it into its owner's graveyard. You may cast that card without paying its mana cost
    /// for as long as it remains exiled.", which a card writes as a question of the target, asked
    /// before it is countered: Thranduil's Decree.
    pub(in crate::render) fn counter_permanent_to_cast(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Is(spells @ Objects::Target(_), Filter::Types(Types::PERMANENT)) = condition
        else {
            return None;
        };
        let (Some(&Effect::Counter(other)), &Effect::Sequence([exiles, permits])) =
            (otherwise, then)
        else {
            return None;
        };
        let exiles_them = matches!(
            *exiles,
            Effect::CounterInto { spells: exiled, zone: Zone::Exile } if exiled == spells
        );
        let permits_them = matches!(
            *permits,
            Effect::PermitCast {
                player: Players::You,
                cards: Objects::Those,
                duration: Duration::Indefinite,
                terms,
            } if terms == CastTerms::FREE
        );
        if other != spells || !exiles_them || !permits_them {
            return None;
        }
        Some(vec![
            self.acts(("counter", "counters"), spells, ""),
            "if a permanent spell is countered this way, exile it instead of putting it into its \
             owner's graveyard"
                .to_owned(),
            "you may cast that card without paying its mana cost for as long as it remains exiled"
                .to_owned(),
        ])
    }
}
