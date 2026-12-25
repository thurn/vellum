// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Harvest {2}{B}
//! Instant
//!
//! Put any number of target creature cards from your graveyard on top of your library.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 3b1e7ff517ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneHarvest
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                put_into_library(target(), LibraryPosition::Top),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
