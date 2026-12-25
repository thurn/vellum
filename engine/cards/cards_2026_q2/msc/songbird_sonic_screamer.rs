// Generated from the card store by `just card header`: notes go below the end marker.
//! Songbird, Sonic Screamer {1}{B}
//! Legendary Creature — Human Villain, 2/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Discard a card: Songbird gains flying until end of turn. (She can't be blocked except by
//! creatures with flying or reach.)
// End of the generated card header.
// Provisional (unread 1e64e61482e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongbirdSonicScreamer
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
