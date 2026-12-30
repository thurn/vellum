// Generated from the card store by `just card header`: notes go below the end marker.
//! Nautiloid Ship {4}
//! Artifact — Vehicle, 5/5
//!
//! Flying
//! When this Vehicle enters, exile target player's graveyard.
//! Whenever this Vehicle deals combat damage to a player, you may put a creature card exiled with
//! this Vehicle onto the battlefield under your control.
//! Crew 3
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::NautiloidShip
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&exile_linked(graveyard_of(&target_player()))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_choose(
                you(),
                matching(&exiled_with_this(), creature()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ])),
        Ability::crew(3),
    ])
    .card();
