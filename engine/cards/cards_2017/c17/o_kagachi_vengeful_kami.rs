// Generated from the card store by `just card header`: notes go below the end marker.
//! O-Kagachi, Vengeful Kami {1}{W}{U}{B}{R}{G}
//! Legendary Creature — Dragon Spirit, 6/6
//!
//! Flying, trample
//! Whenever O-Kagachi deals combat damage to a player, if that player attacked you during their
//! last turn, exile target nonland permanent that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OKagachiVengefulKami
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::AttackedYouLastTurn(Players::ThatPlayer))
            .target(
                &TargetSpec::permanent(Filter::Not(&Filter::Types(Types::LAND)))
                    .that_player_controls(),
            )
            .effect(&exile(target())),
    ])
    .card();
