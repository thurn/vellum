// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollowhenge Scavenger {3}{G}{G}
//! Creature — Elemental, 4/5
//!
//! Morbid — When this creature enters, if a creature died this turn, you gain 5 life.
// End of the generated card header.
// Phase draft b621b219eba9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HollowhengeScavenger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&gain_life(you(), 5))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
