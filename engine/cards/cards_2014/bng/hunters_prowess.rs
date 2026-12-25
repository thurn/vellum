// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Prowess {4}{G}
//! Sorcery
//!
//! Until end of turn, target creature gets +3/+3 and gains trample and "Whenever this creature
//! deals combat damage to a player, draw that many cards."
// End of the generated card header.
// Provisional (unread 5fde69afd1a8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntersProwess
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();
