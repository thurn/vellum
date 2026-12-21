// Generated from the card store by `just card header`: notes go below the end marker.
//! Senate Guildmage {W}{U}
//! Creature — Human Wizard, 2/2
//!
//! {W}, {T}: You gain 2 life.
//! {U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft caead96ca4d7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SenateGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&gain_life(you(), 2)),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
