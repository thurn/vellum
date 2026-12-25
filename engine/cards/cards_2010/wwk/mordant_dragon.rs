// Generated from the card store by `just card header`: notes go below the end marker.
//! Mordant Dragon {3}{R}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! {1}{R}: This creature gets +1/+0 until end of turn.
//! Whenever this creature deals combat damage to a player, you may have it deal that much damage to
//! target creature that player controls.
// End of the generated card header.
// Provisional (unread 044a28f10a5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MordantDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Carried,
                },
            )),
    ])
    .card();
