// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Swallower {2}{G}{G}
//! Creature — Wurm, 3/3
//!
//! Trample
//! Delirium — At the beginning of your upkeep, if there are four or more card types among cards in
//! your graveyard, put three +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread 75978b7c938b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSwallower
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 3)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
