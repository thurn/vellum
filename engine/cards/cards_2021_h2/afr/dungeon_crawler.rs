// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeon Crawler {B}
//! Creature — Zombie, 2/1
//!
//! This creature enters tapped.
//! Whenever you complete a dungeon, you may return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DungeonCrawler
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::completes_dungeon(Players::You))
            .in_zones(ZoneSet::GRAVEYARD)
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
