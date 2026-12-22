// Generated from the card store by `just card header`: notes go below the end marker.
//! Gingerbread Hunter {4}{G}
//! Creature — Giant, 5/5
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//!
//! Puny Snack {2}{B}
//! Instant — Adventure
//!
//! Target creature gets -2/-2 until end of turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft 509f6a51a14b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = card_with_shape(
    Card::GingerbreadHunter,
    PrintedShape::GingerbreadHunter,
    &[
        Printed::GingerbreadHunter.abilities(&[when_enters(&create_tokens(you(), &FOOD, 1))]),
        Printed::PunySnack.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        )]),
    ],
)
.creating(&[&FOOD]);
