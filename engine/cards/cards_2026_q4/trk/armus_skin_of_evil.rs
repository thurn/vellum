// Generated from the card store by `just card header`: notes go below the end marker.
//! Armus, Skin of Evil {5}{B}{B}
//! Legendary Creature — Ooze Horror, 6/6
//!
//! Menace
//! At the beginning of your end step, target opponent discards two cards.
//! {2}{B}, Discard this card: Target creature gets -4/-4 until end of turn.
// End of the generated card header.
// Provisional (unread 2e5cf65adc7e, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmusSkinOfEvil
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 2)),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
