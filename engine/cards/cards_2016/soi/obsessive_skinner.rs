// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsessive Skinner {1}{G}
//! Creature — Human Rogue, 1/1
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! Delirium — At the beginning of each opponent's upkeep, if there are four or more card types
//! among cards in your graveyard, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 8cfa9da4cc6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsessiveSkinner
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
