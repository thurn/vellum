// Generated from the card store by `just card header`: notes go below the end marker.
//! Skithiryx, the Blight Dragon {3}{B}{B}
//! Legendary Creature — Phyrexian Dragon Skeleton, 4/4
//!
//! Flying
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {B}: Skithiryx gains haste until end of turn.
//! {B}{B}: Regenerate Skithiryx.
// End of the generated card header.
// Provisional (unread ceca63746c4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkithiryxTheBlightDragon
    .keywords(Keywords::FLYING.union(Keywords::INFECT))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}{B}"))).effect(&regenerate(this())),
    ])
    .card();
