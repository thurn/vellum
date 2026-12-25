// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunder the Gateway {1}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy target nontoken artifact or enchantment an opponent controls. Incubate 2. (Create an
//! Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms
//! into a 0/0 Phyrexian artifact creature.)
//! • Incubate 2, then transform an Incubator token you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunderTheGateway
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                destroy(target()),
                Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2))),
            ]),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::EachOpponent),
            ]))],
        ),
        Mode::new(
            &sequence(&[
                Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2))),
                choose(
                    you(),
                    permanents(Filter::All(&[
                        Filter::Token,
                        Filter::Subtype(Subtype::Incubator),
                        Filter::Whose(&Players::You),
                    ])),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                transform(those()),
            ]),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
