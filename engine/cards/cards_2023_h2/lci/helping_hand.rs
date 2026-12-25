// Generated from the card store by `just card header`: notes go below the end marker.
//! Helping Hand {W}
//! Sorcery
//!
//! Return target creature card with mana value 3 or less from your graveyard to the battlefield
//! tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::HelpingHand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
