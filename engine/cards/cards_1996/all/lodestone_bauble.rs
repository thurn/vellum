// Generated from the card store by `just card header`: notes go below the end marker.
//! Lodestone Bauble {0}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Put up to four target basic land cards from a player's
//! graveyard on top of their library in any order. That player draws a card at the beginning of the
//! next turn's upkeep.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::LodestoneBauble
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .targeting(&[
                TargetSpec::player(),
                TargetSpec::up_to(4, TargetKind::GraveyardCard, BASIC_LAND).owned_by_target(0),
            ])
            .effect(&sequence(&[
                put_into_library(nth_target(1), LibraryPosition::TopAnyOrderByController),
                delay_for_player(1, target_player()),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep))
            .effect(&draw(Players::ThatPlayer, 1)),
    ])
    .card();
