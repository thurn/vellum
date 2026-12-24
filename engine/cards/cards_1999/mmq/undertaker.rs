// Generated from the card store by `just card header`: notes go below the end marker.
//! Undertaker {1}{B}
//! Creature — Human Spellshaper, 1/1
//!
//! {B}, {T}, Discard a card: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 441a8188db61, rulings, ui): `just set debt` says what is left to settle.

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
