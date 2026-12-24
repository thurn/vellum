// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravening Warg {1}{B}
//! Creature — Wolf, 2/2
//!
//! Deathtouch
//! Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater,
//! you gain 2 life.
// End of the generated card header.
// Provisional (unread 0fb14899b825, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaveningWarg
    .keywords(Keywords::DEATHTOUCH)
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
        .effect(&gain_life(you(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
