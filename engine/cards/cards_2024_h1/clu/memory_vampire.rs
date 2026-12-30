// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Vampire {4}{U}{B}
//! Creature — Vampire Detective, 4/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, any number of target players each mill
//! that many cards. Then you may collect evidence 9. When you do, you may cast target nonland card
//! from defending player's graveyard without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryVampire
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
            .effect(&sequence(&[
                Effect::Mill {
                    player: nth_target_player(0),
                    count: Amount::Carried,
                },
                may_pay_cost(you(), Cost::collect_evidence(9)),
                reflexive(if_you_do(), 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(nonland()).that_player_controls())
            .effect(&may_cast_free(you(), target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
