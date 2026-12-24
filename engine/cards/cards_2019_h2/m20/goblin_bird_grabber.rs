// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Bird-Grabber {1}{R}
//! Creature — Goblin, 2/1
//!
//! {R}: This creature gains flying until end of turn. Activate only if you control a creature with
//! flying.
// End of the generated card header.
// Provisional (unread d0398e81a439, rulings, ui): `just set debt` says what is left to settle.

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
