// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornery Dilophosaur {3}{G}
//! Creature — Dinosaur, 2/2
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever this creature attacks, if you control a creature with power 4 or greater, this creature
//! gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 3d3ffb9cd629, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrneryDilophosaur
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
