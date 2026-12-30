// Generated from the card store by `just card header`: notes go below the end marker.
//! Hezrou {5}{B}{B}
//! Creature — Frog Demon, 6/6
//!
//! Whenever one or more creatures you control become blocked, each blocking creature gets -1/-1
//! until end of turn.
//!
//! Demonic Stench {B}
//! Instant — Adventure
//!
//! Each creature that blocked this turn gets -1/-1 until end of turn. (Then exile this card. You
//! may cast the creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever one or more creatures you control become blocked".
const YOURS_BLOCKED: Trigger = Trigger::of(
    TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = card_with_shape(
    Card::Hezrou,
    PrintedShape::Hezrou,
    &[
        Printed::Hezrou.abilities(&[Ability::triggered(&YOURS_BLOCKED).effect(&modify(
            permanents(Filter::All(&[creature(), Filter::Blocking])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))]),
        Printed::DemonicStench.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[creature(), Filter::BlockedThisTurn])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))]),
    ],
);
