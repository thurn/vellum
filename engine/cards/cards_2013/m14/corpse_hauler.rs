// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Hauler {1}{B}
//! Creature — Human Rogue, 2/1
//!
//! {2}{B}, Sacrifice this creature: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread aa28fd9bdf2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseHauler
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
