// Generated from the card store by `just card header`: notes go below the end marker.
//! Tazeem Roilmage {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! When this creature enters, if it was kicked, return target instant or sorcery card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread f8fa5ad77543, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TazeemRoilmage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
