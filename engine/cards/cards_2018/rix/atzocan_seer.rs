// Generated from the card store by `just card header`: notes go below the end marker.
//! Atzocan Seer {1}{G}{W}
//! Creature — Human Druid, 2/3
//!
//! {T}: Add one mana of any color.
//! Sacrifice this creature: Return target Dinosaur card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 6d6f0247f752: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtzocanSeer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
