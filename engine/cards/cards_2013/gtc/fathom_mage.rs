// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Mage {2}{G}{U}
//! Creature — Human Wizard, 1/1
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Whenever a +1/+1 counter is put on this creature, you may draw a card.
// End of the generated card header.
// Provisional (unread 21c129748bb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FathomMage
        .abilities(
            &[
                Ability::evolve(),
                Ability::triggered(
                    &const {
                        Trigger::counters_put(
                            Some(CounterKind::PlusOne),
                            vellum_card::Subject::This,
                        )
                    },
                )
                .effect(&may(you(), &draw(you(), 1))),
            ],
        )
        .card();
