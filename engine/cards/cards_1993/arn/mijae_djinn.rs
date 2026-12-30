// Generated from the card store by `just card header`: notes go below the end marker.
//! Mijae Djinn {R}{R}{R}
//! Creature — Djinn, 6/3
//!
//! Whenever this creature attacks, flip a coin. If you lose the flip, remove this creature from
//! combat and tap it.
// End of the generated card header.
// Provisional (unread eb5c50e2ed8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::MijaeDjinn
    .abilities(&[whenever_attacks(&sequence(&[
        flip_coin(you()),
        if_then(
            if_you_lose_the_flip(),
            &sequence(&[
                Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    this(),
                ))),
                Effect::Tap(this()),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
