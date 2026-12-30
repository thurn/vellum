// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvest Mage {G}
//! Creature — Human Spellshaper, 1/1
//!
//! {G}, {T}, Discard a card: Until end of turn, if you tap a land for mana, it produces one mana of
//! a color of your choice instead of any other type and amount.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_OF_YOUR_CHOICE: ManaChange = ManaChange::ReplaceWithChosen {
    tapped: Filter::Types(Types::LAND),
    amount: ChosenManaAmount::One,
};

pub static CARD: CardDef = Printed::HarvestMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&change_mana(&ONE_OF_YOUR_CHOICE, Duration::EndOfTurn))])
    .card();
