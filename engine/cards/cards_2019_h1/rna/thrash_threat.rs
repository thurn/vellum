// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrash {R/G}{R/G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature or planeswalker
//! you don't control.
//!
//! Threat {2}{R}{G}
//! Sorcery
//!
//! Create a 4/4 red and green Beast creature token with trample.
// End of the generated card header.
// Provisional (unread d19d22a55a89, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thrash // Threat
static BEAST: CardDef = Token::BeastToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = card_with_shape(
    Card::ThrashThreat,
    PrintedShape::Thrash,
    &[
        Printed::Thrash.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Whose(&Players::You)),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::PLANESWALKER),
                            Filter::Not(&Filter::Whose(&Players::You)),
                        ]),
                    ]),
                ),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ))]),
        Printed::Threat.abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 1))]),
    ],
)
.creating(&[&BEAST]);
