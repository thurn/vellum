// Generated from the card store by `just card header`: notes go below the end marker.
//! Undertaker {1}{B}
//! Creature — Human Spellshaper, 1/1
//!
//! {B}, {T}, Discard a card: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 441a8188db61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Undertaker
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_hand(target()))])
    .card();
