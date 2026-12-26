// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Mindripper {3}{B}
//! Creature — Dauthi Minion, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, defending
//! player discards three cards.
// End of the generated card header.
// Provisional (unread 75dbb8945f3e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiMindripper
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &discard(defending_player(), 3)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
