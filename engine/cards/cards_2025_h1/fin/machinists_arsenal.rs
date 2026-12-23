// Generated from the card store by `just card header`: notes go below the end marker.
//! Machinist's Arsenal {4}{W}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+2 for each artifact you control and is an Artificer in addition to
//! its other types.
//! Machina — Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::MachinistsArsenal
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                    PtSigns::Plus,
                ),
                Modification::AddSubtype(Subtype::Artificer),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .flavor_words(&[FlavorWord::new(2, "Machina")])
    .card()
    .creating(&[&HERO]);
