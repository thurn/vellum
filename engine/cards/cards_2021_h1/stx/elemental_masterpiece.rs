// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Masterpiece {5}{U}{R}
//! Sorcery
//!
//! Create two 4/4 blue and red Elemental creature tokens.
//! {U/R}{U/R}, Discard this card: Create a Treasure token. (It's an artifact with "{T}, Sacrifice
//! this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread e4f7dc7fb365, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elemental Masterpiece
use crate::tokens::TREASURE;
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::ElementalMasterpiece
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &ELEMENTAL, 2)),
        Ability::activated(Cost::of(mana("{U/R}{U/R}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&ELEMENTAL, &TREASURE]);
