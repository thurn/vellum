// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad of the Ilysian Grove {2}{G}
//! Enchantment Creature — Nymph Dryad, 2/4
//!
//! You may play an additional land on each of your turns.
//! Lands you control are every basic land type in addition to their other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::DryadOfTheIlysianGrove
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddEveryBasicLandType],
        }),
    ])
    .card();
