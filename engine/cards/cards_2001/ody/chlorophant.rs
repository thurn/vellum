// Generated from the card store by `just card header`: notes go below the end marker.
//! Chlorophant {G}{G}{G}
//! Creature — Elemental, 1/1
//!
//! At the beginning of your upkeep, you may put a +1/+1 counter on this creature.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature has "At
//! the beginning of your upkeep, you may put another +1/+1 counter on this creature."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chlorophant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
    ])
    .card();
