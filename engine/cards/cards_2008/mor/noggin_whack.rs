// Generated from the card store by `just card header`: notes go below the end marker.
//! Noggin Whack {2}{B}{B}
//! Kindred Sorcery — Rogue
//!
//! Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this
//! turn with a Rogue.)
//! Target player reveals three cards from their hand. You choose two of them. That player discards
//! those cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

pub static CARD: CardDef = Printed::NogginWhack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_cards_among(target_player(), hand_of(&target_player()), 3),
            reveal(those()),
            choose_cards_among(you(), those(), 2),
            discard_cards(those()),
        ]))])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{1}{B}"))])
    .card();
