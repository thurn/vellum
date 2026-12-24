// Generated from the card store by `just card header`: notes go below the end marker.
//! Atzocan Seer {1}{G}{W}
//! Creature — Human Druid, 2/3
//!
//! {T}: Add one mana of any color.
//! Sacrifice this creature: Return target Dinosaur card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 6d6f0247f752, rulings, ui): `just set debt` says what is left to settle.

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
