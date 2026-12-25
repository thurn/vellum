// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammer of Bogardan {1}{R}{R}
//! Sorcery
//!
//! Hammer of Bogardan deals 3 damage to any target.
//! {2}{R}{R}{R}: Return this card from your graveyard to your hand. Activate only during your
//! upkeep.
// End of the generated card header.
// Provisional (unread b80cf0203274, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerOfBogardan
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::mana(mana("{2}{R}{R}{R}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
