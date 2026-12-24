// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergency Holographic Crew {3}{U}
//! Artifact Creature — Illusion Officer, 3/4
//!
//! When this creature enters, choose one —
//! • Return target Spacecraft card from your graveyard to your hand.
//! • Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread c57036ba2dd2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmergencyHolographicCrew
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Spacecraft),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(&surveil(you(), 2), &[]),
        ])),
    ])
    .card();
