// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapphire Charm {U}
//! Instant
//!
//! Choose one —
//! • Target player draws a card at the beginning of the next turn's upkeep.
//! • Target creature gains flying until end of turn.
//! • Target creature an opponent controls phases out. (While it's phased out, it's treated as
//! though it doesn't exist. It phases in before its controller untaps during their next untap
//! step.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SapphireCharm
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &delay_for_player(1, target_player()),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &phase_out(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )],
            ),
        ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep))
            .effect(&draw(Players::ThatPlayer, 1)),
    ])
    .card();
