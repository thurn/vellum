// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhoira's Toolbox {2}
//! Artifact Creature — Insect, 1/1
//!
//! {2}: Regenerate target artifact creature.
// End of the generated card header.
// Provisional (unread ff249fc27a63, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JhoirasToolbox
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&regenerate(target()))])
    .card();
