// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Spiral {4}{U}
//! Sorcery
//!
//! Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they
//! create a tapped 1/1 blue Fish creature token before its other effects.)
//! Target player draws three cards. If the gift was promised, tap target creature an opponent
//! controls and put a stun counter on it. (If a permanent with a stun counter would become
//! untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, GIFT_A_TAPPED_FISH};

pub static CARD: CardDef = Printed::MindSpiral
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ]))
            .if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_TAPPED_FISH),
            draw(target_player(), 3),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &sequence(&[
                    Effect::Tap(nth_target(1)),
                    add_counters(nth_target(1), CounterKind::Stun, 1),
                ]),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FISH]);
