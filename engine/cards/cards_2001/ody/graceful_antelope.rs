// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Antelope {2}{W}{W}
//! Creature — Antelope, 1/4
//!
//! Plainswalk (This creature can't be blocked as long as defending player controls a Plains.)
//! Whenever this creature deals combat damage to a player, you may have target land become a Plains
//! until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracefulAntelope
    .keywords(Keywords::PLAINSWALK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::SetLandTypes(BasicLandTypes::PLAINS)],
                    Duration::WhileSource(SourceBound::UNTIL_LEAVES),
                ),
            )),
    ])
    .card();
