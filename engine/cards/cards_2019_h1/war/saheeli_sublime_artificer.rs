// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli, Sublime Artificer {1}{U/R}{U/R}
//! Legendary Planeswalker — Saheeli, loyalty 5
//!
//! Whenever you cast a noncreature spell, create a 1/1 colorless Servo artifact creature token.
//! −2: Target artifact you control becomes a copy of another target artifact or creature you
//! control until end of turn, except it's an artifact in addition to its other types.
// End of the generated card header.
// Provisional (unread 0ced1e794e24, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saheeli, Sublime Artificer
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::SaheeliSublimeArtificer
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&create_tokens(
            you(),
            &SERVO,
            1,
        )),
        Ability::activated(Cost::loyalty(-2))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )
                .distinct(),
            ])
            .effect(&Effect::BecomeCopy {
                objects: target(),
                of: nth_target(1),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card()
    .creating(&[&SERVO]);
