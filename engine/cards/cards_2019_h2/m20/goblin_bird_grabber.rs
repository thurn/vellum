// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Bird-Grabber {1}{R}
//! Creature — Goblin, 2/1
//!
//! {R}: This creature gains flying until end of turn. Activate only if you control a creature with
//! flying.
// End of the generated card header.
// Phase draft d0398e81a439: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBirdGrabber
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
