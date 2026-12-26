// Generated from the card store by `just card header`: notes go below the end marker.
//! Westgate Regent {3}{B}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! Ward—Discard a card. (Whenever this creature becomes the target of a spell or ability an
//! opponent controls, counter it unless that player discards a card.)
//! Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WestgateRegent
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
