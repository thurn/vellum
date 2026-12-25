// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortis Dogs {3}{B}
//! Creature — Phyrexian Dog, 2/2
//!
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
//! When this creature dies, target player loses life equal to its power.
// End of the generated card header.
// Provisional (unread d680ae6357ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MortisDogs
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::player())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
