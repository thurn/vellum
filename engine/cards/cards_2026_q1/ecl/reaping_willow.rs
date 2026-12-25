// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaping Willow {1}{W/B}{W/B}{W/B}
//! Creature — Treefolk Cleric, 3/6
//!
//! Lifelink
//! This creature enters with two -1/-1 counters on it.
//! {1}{W/B}, Remove two counters from this creature: Return target creature card with mana value 3
//! or less from your graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 3e5733b31386, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapingWillow
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{W/B}{1}"), &[CostPart::remove_any_n(2)]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
