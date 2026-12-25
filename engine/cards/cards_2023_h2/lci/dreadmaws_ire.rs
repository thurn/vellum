// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadmaw's Ire {R}
//! Instant
//!
//! Until end of turn, target attacking creature gets +2/+2 and gains trample and "Whenever this
//! creature deals combat damage to a player, destroy target artifact that player controls."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BREAKS_ARTIFACT: Ability = Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
    .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)).that_player_controls())
    .effect(&destroy(target()));

pub static CARD: CardDef = Printed::DreadmawsIre
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Attacking,
        ])))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .grants(&[BREAKS_ARTIFACT])
    .card();
