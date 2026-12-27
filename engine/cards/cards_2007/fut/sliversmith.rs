// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliversmith {2}
//! Artifact Creature — Spellshaper, 1/1
//!
//! {1}, {T}, Discard a card: Create a 1/1 colorless Sliver artifact creature token named Metallic
//! Sliver.
// End of the generated card header.
// Provisional (unread 54a9ca7133d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sliversmith
static METALLIC_SLIVER: CardDef = Token::MetallicSliver.card();

pub static CARD: CardDef = Printed::Sliversmith
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &METALLIC_SLIVER, 1))])
    .card()
    .creating(&[&METALLIC_SLIVER]);
