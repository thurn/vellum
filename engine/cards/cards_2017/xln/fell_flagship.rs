// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Flagship {3}
//! Artifact — Vehicle, 3/3
//!
//! Pirates you control get +1/+0.
//! Whenever this Vehicle deals combat damage to a player, that player discards a card.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 4bcf2600f3ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FellFlagship
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Pirate),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
        Ability::crew(3),
    ])
    .card();
