// Generated from the card store by `just card header`: notes go below the end marker.
//! Brigid's Command {1}{G}{W}
//! Kindred Sorcery — Kithkin
//!
//! Choose two —
//! • Create a token that's a copy of target Kithkin you control.
//! • Target player creates a 1/1 green and white Kithkin creature token.
//! • Target creature you control gets +3/+3 until end of turn.
//! • Target creature you control fights target creature an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KITHKIN: CardDef = Token::KithkinToken.card();

pub static CARD: CardDef = Printed::BrigidsCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &create_copy(you(), target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Kithkin),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &create_tokens(target_player(), &KITHKIN, 1),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(3, 3)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &fight(target(), nth_target(1)),
                &[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ),
                ],
            ),
        ],
    ))])
    .card()
    .creating(&[&KITHKIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
