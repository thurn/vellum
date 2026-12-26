// Generated from the card store by `just card header`: notes go below the end marker.
//! Infuse with Vitality {B}{G}
//! Instant
//!
//! Until end of turn, target creature gains deathtouch and "When this creature dies, return it to
//! the battlefield tapped under its owner's control."
//! You gain 2 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::InfuseWithVitality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::TriggeredOnIn(Zone::Graveyard),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
