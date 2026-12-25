// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Trufflesnout {1}{G}
//! Creature — Boar, 3/1
//!
//! Whenever this creature attacks alone, create a Food token. (It's an artifact with "{2}, {T},
//! Sacrifice this token: You gain 3 life.")
//!
//! Go Hog Wild {1}{G}
//! Instant — Adventure
//!
//! Target creature gets +2/+2 until end of turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (unread 2c93f2d141c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = card_with_shape(
    Card::IntrepidTrufflesnout,
    PrintedShape::IntrepidTrufflesnout,
    &[
        Printed::IntrepidTrufflesnout.abilities(&[Ability::triggered(
            &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
        )
        .effect(&create_tokens(you(), &FOOD, 1))]),
        Printed::GoHogWild.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        )]),
    ],
)
.creating(&[&FOOD]);
