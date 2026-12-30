// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncover the Moon-Letters {3}{U}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, you may draw X cards, where X is the amount of mana spent
//! to cast that spell. If you do, discard two cards.
// End of the generated card header.
// Provisional (unread 75fe4c3d2a03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncoverTheMoonLetters
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .where_x()
            .effect(&sequence(&[
                may(
                    you(),
                    &Effect::Draw {
                        player: you(),
                        count: Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                    },
                ),
                if_then(Condition::Did, &discard(you(), 2)),
            ])),
    ])
    .card();
