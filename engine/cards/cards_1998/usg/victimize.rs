// Generated from the card store by `just card header`: notes go below the end marker.
//! Victimize {2}{B}
//! Sorcery
//!
//! Choose two target creature cards in your graveyard. Sacrifice a creature. If you do, return the
//! chosen cards to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Victimize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
        ))
        .effect(&sequence(&[
            sacrifice_chosen(you(), creature(), 1),
            if_then(
                if_you_do(),
                &put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: None,
                    tapped: true,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ),
        ]))])
    .card();
