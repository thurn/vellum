// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder of Unity {R}{W}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You draw two cards and you lose 2 life.
//! II, III — Whenever a creature you control enters this turn, each opponent loses 1 life and you
//! gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ThunderOfUnity
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[draw(you(), 2), lose_life(you(), 2)])),
        Ability::chapters::<2, 3>().effect(&grant_trigger(2)),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[creature(), yours()])),
            )
            .until(Duration::EndOfTurn),
        )
        // Not a drain: you gain 1 life however many opponents lose it.
        .effect(&sequence(&[
            lose_life(Players::EachOpponent, 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
