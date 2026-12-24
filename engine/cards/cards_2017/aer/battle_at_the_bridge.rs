// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle at the Bridge {X}{B}
//! Sorcery
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Target creature gets -X/-X until end of turn. You gain X life.
// End of the generated card header.
// Provisional (unread 12706540b6b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleAtTheBridge
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            ),
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .card();
