// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootha, Mercurial Artist {1}{U}{R}
//! Legendary Creature — Orc Shaman, 1/4
//!
//! {2}, Return Rootha to its owner's hand: Copy target instant or sorcery spell you control. You
//! may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread 1258a385e403, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoothaMercurialArtist
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::RETURN_THIS]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
            ))
            .effect(&copy_spell(target())),
    ])
    .card();
