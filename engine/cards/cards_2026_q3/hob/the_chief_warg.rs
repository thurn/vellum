// Generated from the card store by `just card header`: notes go below the end marker.
//! The Chief Warg {2}{B}{G}
//! Legendary Creature — Wolf, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Ferocious — Whenever you attack while you control a creature with power 4 or greater, you draw a
//! card and lose 1 life.
// End of the generated card header.
// Provisional (unread 45735d7db637, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheChiefWarg
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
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
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
