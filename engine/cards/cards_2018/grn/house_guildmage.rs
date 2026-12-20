// Generated from the card store by `just card header`: notes go below the end marker.
//! House Guildmage {U}{B}
//! Creature — Human Wizard, 2/2
//!
//! {1}{U}, {T}: Target creature doesn't untap during its controller's next untap step.
//! {2}{B}, {T}: Surveil 2. (Look at the top two cards of your library, then put any number of them
//! into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Phase draft 133c9c71b430: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HouseGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&skip_next_untap(target())),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP])).effect(&surveil(you(), 2)),
    ])
    .card();
