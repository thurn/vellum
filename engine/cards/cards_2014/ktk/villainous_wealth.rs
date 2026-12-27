// Generated from the card store by `just card header`: notes go below the end marker.
//! Villainous Wealth {X}{B}{G}{U}
//! Sorcery
//!
//! Target opponent exiles the top X cards of their library. You may cast any number of spells with
//! mana value X or less from among them without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A spell "with mana value X or less" has less than X plus one.
const MORE_THAN_X: Amount = Amount::Plus(1, &Amount::X);

pub static CARD: CardDef = Printed::VillainousWealth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            exile(top_of_library_amount(&target_player(), &Amount::X)),
            may_cast_any_number_free(you(), those(), MORE_THAN_X),
        ]))])
    .card();
