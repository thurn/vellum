// Generated from the card store by `just card header`: notes go below the end marker.
//! Scaretiller {4}
//! Artifact Creature — Scarecrow, 1/4
//!
//! Whenever this creature becomes tapped, choose one —
//! • You may put a land card from your hand onto the battlefield tapped.
//! • Return target land card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread b1f3ff0a29be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Scaretiller
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&PutOnto {
                        tapped: true,
                        ..onto_battlefield(those())
                    }),
                ]),
                &[],
            ),
            Mode::new(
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
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                )],
            ),
        ])),
    ])
    .card();
