// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Encore {2}{B}
//! Sorcery
//!
//! Put target creature card from an opponent's graveyard onto the battlefield under your control.
//! It gains haste. Exile it at the beginning of the next end step. If that creature would leave the
//! battlefield, exile it instead of putting it anywhere else.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GruesomeEncore
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
                exile_instead_if_it_leaves(those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();
