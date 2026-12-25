// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanweir, the Writhing Township
//! Legendary Creature — Eldrazi Ooze, 7/4
//!
//! Trample, haste
//! Whenever Hanweir attacks, create two 3/2 colorless Eldrazi Horror creature tokens that are
//! tapped and attacking.
// End of the generated card header.
// Provisional (unread 6671731bcb68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hanweir, the Writhing Township
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::HanweirTheWrithingTownship,
    PrintedShape::HanweirTheWrithingTownship,
    &[Printed::HanweirTheWrithingTownship
        .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
        .abilities(&[whenever_attacks(&create_attacking_tokens(
            you(),
            &ELDRAZI_HORROR,
            2,
            each_opponent(),
        ))])],
)
.creating(&[&ELDRAZI_HORROR]);
