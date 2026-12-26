// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm the Citadel {4}{G}
//! Sorcery
//!
//! Until end of turn, creatures you control get +2/+2 and gain "Whenever this creature deals combat
//! damage to a player or planeswalker, destroy target artifact or enchantment defending player
//! controls."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DESTROYS: Ability =
    Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
            Filter::Whose(&Players::DefendingPlayer),
        ])))
        .effect(&destroy(target()));

pub static CARD: CardDef = Printed::StormTheCitadel
    .abilities(&[Ability::spell().effect(&modify(
        permanents(creature_you_control()),
        &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[DESTROYS])
    .card();
