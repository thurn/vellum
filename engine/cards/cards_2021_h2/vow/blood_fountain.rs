// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Fountain {B}
//! Artifact
//!
//! When this artifact enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a
//! card, Sacrifice this token: Draw a card.")
//! {3}{B}, {T}, Sacrifice this artifact: Return up to two target creature cards from your graveyard
//! to your hand.
// End of the generated card header.
// Phase draft 301cd84cf3f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BloodFountain
    .abilities(&[
        when_enters(&create_tokens(you(), &BLOOD, 1)),
        Ability::activated(Cost::of(
            mana("{3}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card()
    .creating(&[&BLOOD]);
