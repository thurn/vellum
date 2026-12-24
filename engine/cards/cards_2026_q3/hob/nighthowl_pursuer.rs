// Generated from the card store by `just card header`: notes go below the end marker.
//! Nighthowl Pursuer {B}
//! Creature — Wolf, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater,
//! this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 7da8882a912f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NighthowlPursuer
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .triggers_while(&Condition::Compare(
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
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
