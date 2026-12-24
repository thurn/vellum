// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes' Hangout {R}
//! Sorcery
//!
//! Choose one —
//! • Date Night — Exile the top two cards of your library. Choose one of them. Until the end of
//! your next turn, you may play that card.
//! • Patrol Night — One or two target creatures each get +1/+0 and gain first strike until end of
//! turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroesHangout
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        shared: None,
        spree: false,
        escalate: ManaCost::NONE,
        modes: &[
            Mode::new(
                &sequence(&[
                    exile(top_of_library(&you(), 2)),
                    choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played(),
                    ),
                ]),
                &[],
            )
            .costed(ManaCost::NONE, Some("Date Night")),
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature().range(1, 2)],
            )
            .costed(ManaCost::NONE, Some("Patrol Night")),
        ],
    })])
    .card();
