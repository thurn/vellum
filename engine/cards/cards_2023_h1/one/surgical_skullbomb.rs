// Generated from the card store by `just card header`: notes go below the end marker.
//! Surgical Skullbomb {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Draw a card.
//! {2}{U}, Sacrifice this artifact: Return target creature to its owner's hand. Draw a card.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 24a93cf75b12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgicalSkullbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .card();
