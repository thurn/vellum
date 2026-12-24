// Generated from the card store by `just card header`: notes go below the end marker.
//! Namora, the Sea Queen {2}{U}
//! Legendary Creature — Mutant Merfolk Hero, 2/3
//!
//! Flying
//! Power-up — {5}{U}: Put a +1/+1 counter on Namora. Create two 1/1 blue Merfolk creature tokens.
//! (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this
//! turn.)
// End of the generated card header.
// Provisional (unread fcaa0f5bc474, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Namora, the Sea Queen
static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef = Printed::NamoraTheSeaQueen
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{U}")))
        .power_up()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tokens(you(), &MERFOLK, 2),
        ]))])
    .card()
    .creating(&[&MERFOLK]);
