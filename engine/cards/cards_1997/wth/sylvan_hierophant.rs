// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Hierophant {1}{G}
//! Creature — Human Cleric, 1/2
//!
//! When this creature dies, exile it, then return another target creature card from your graveyard
//! to your hand.
// End of the generated card header.
// Provisional (unread ca6bc7489b4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanHierophant
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            return_to_hand(target()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();
