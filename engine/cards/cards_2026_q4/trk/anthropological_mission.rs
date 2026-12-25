// Generated from the card store by `just card header`: notes go below the end marker.
//! Anthropological Mission {2}{U}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, put a quest counter on this enchantment. Draw a card.
//! Then discard a card unless this enchantment has three or more quest counters on it.
// End of the generated card header.
// Provisional (unread c61c41f39c55, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnthropologicalMission
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::StopThen])
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Quest, 1),
                draw(you(), 1),
                if_then(
                    Condition::Not(&Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Quest),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    )),
                    &discard(you(), 1),
                ),
            ])),
    ])
    .card();
