// Generated from the card store by `just card header`: notes go below the end marker.
//! Flatman {3}{G}
//! Legendary Creature — Mutant Hero, 1/10
//!
//! Origami-Fu — {2}{G}: Switch Flatman's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread cf61d3e1f7ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flatman
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Origami-Fu")])
    .card();
