// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonebind Orator {1}{B}
//! Creature — Squirrel Warlock Bard, 2/2
//!
//! {3}{B}, Exile this card from your graveyard: Return another target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Phase draft 69d27f21359a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonebindOrator
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .target(
        &TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        )
        .other(),
    )
    .effect(&return_to_hand(target()))])
    .card();
