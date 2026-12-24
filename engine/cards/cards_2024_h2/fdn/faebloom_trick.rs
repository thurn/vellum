// Generated from the card store by `just card header`: notes go below the end marker.
//! Faebloom Trick {2}{U}
//! Instant
//!
//! Create two 1/1 blue Faerie creature tokens with flying. When you do, tap target creature an
//! opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FaebloomTrick
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &FAERIE, 2),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card()
    .creating(&[&FAERIE]);
