// Generated from the card store by `just card header`: notes go below the end marker.
//! Bala Ged Recovery {2}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
//!
//! Bala Ged Sanctuary
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 317a4f6bba3e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BalaGedRecovery,
    PrintedShape::BalaGedRecovery,
    &[
        Printed::BalaGedRecovery.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target()))]),
        Printed::BalaGedSanctuary.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
