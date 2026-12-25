// Generated from the card store by `just card header`: notes go below the end marker.
//! Glissa, Herald of Predation {3}{B}{G}
//! Legendary Creature — Phyrexian Zombie Elf, 3/5
//!
//! At the beginning of combat on your turn, choose one —
//! • Incubate 2 twice. (To incubate 2, create an Incubator token with two +1/+1 counters on it and
//! "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! • Transform all Incubator tokens you control.
//! • Phyrexians you control gain first strike and deathtouch until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlissaHeraldOfPredation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(
                    &do_times(
                        &Amount::Fixed(2),
                        &Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2))),
                    ),
                    &[],
                ),
                Mode::new(
                    &transform(permanents(Filter::All(&[
                        Filter::Token,
                        Filter::Subtype(Subtype::Incubator),
                        Filter::Whose(&Players::You),
                    ]))),
                    &[],
                ),
                Mode::new(
                    &modify(
                        permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Phyrexian),
                            Filter::Whose(&Players::You),
                        ])),
                        &[Modification::AddKeywords(
                            Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
                        )],
                        Duration::EndOfTurn,
                    ),
                    &[],
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
