// Generated from the card store by `just card header`: notes go below the end marker.
//! Proft, Consulting Detective {1}{U}
//! Legendary Creature — Human Detective, 2/2
//!
//! Whenever you scry or surveil, you may pay {2}. If you do, put a +1/+1 counter on Proft and draw
//! a card. (Draw after you scry or surveil.)
// End of the generated card header.
// Phase draft c7730d1cf648: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProftConsultingDetective
    .abilities(&[
        Ability::triggered(&Trigger::scries_or_surveils(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    draw(you(), 1),
                ]),
            ),
        ])),
    ])
    .card();
