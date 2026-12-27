// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmeadow Lookout {3}{W}
//! Creature — Kithkin Spellshaper, 2/2
//!
//! {W}, {T}, Discard a card: Create a 1/1 white Kithkin Soldier creature token named Goldmeadow
//! Harrier. It has "{W}, {T}: Tap target creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static GOLDMEADOW_HARRIER: CardDef = unprinted_token(
    "Goldmeadow Harrier",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Kithkin, Subtype::Soldier]),
    Colors::WHITE,
    Some((1, 1)),
)
.abilities(
    &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))],
)
.card();

pub static CARD: CardDef = Printed::GoldmeadowLookout
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &GOLDMEADOW_HARRIER, 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&GOLDMEADOW_HARRIER]);
