// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Novice Pyromancer {3}{R}
//! Legendary Planeswalker — Chandra, loyalty 5
//!
//! +1: Elementals you control get +2/+0 until end of turn.
//! −1: Add {R}{R}.
//! −2: Chandra deals 2 damage to any target.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandraNovicePyromancer
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elemental),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-1)).effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(2),
        )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
