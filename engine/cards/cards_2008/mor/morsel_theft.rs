// Generated from the card store by `just card header`: notes go below the end marker.
//! Morsel Theft {2}{B}{B}
//! Kindred Sorcery — Rogue
//!
//! Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this
//! turn with a Rogue.)
//! Target player loses 3 life and you gain 3 life. If this spell's prowl cost was paid, draw a
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

pub static CARD: CardDef = Printed::MorselTheft
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
            if_then(Condition::Paid(CastingKind::Prowl), &draw(you(), 1)),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{1}{B}"))])
    .card();
