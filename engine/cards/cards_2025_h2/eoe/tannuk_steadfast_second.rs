// Generated from the card store by `just card header`: notes go below the end marker.
//! Tannuk, Steadfast Second {2}{R}{R}
//! Legendary Creature — Kavu Pilot, 3/5
//!
//! Other creatures you control have haste.
//! Artifact cards and red creature cards in your hand have warp {2}{R}. (You may cast a card from
//! your hand for its warp cost. Exile that permanent at the beginning of the next end step, then
//! you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TannukSteadfastSecond
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::rule_change(&RuleChange::hand_has_warp(
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::All(&[Filter::Colors(Colors::RED), Filter::Types(Types::CREATURE)]),
            ]),
            mana("{2}{R}"),
        )),
    ])
    .card();
