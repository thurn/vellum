// Generated from the card store by `just card header`: notes go below the end marker.
//! Profane Command {X}{B}{B}
//! Sorcery
//!
//! Choose two —
//! • Target player loses X life.
//! • Return target creature card with mana value X or less from your graveyard to the battlefield.
//! • Target creature gets -X/-X until end of turn.
//! • Up to X target creatures gain fear until end of turn. (They can't be blocked except by
//! artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread edfb5cef4f3b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfaneCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &Effect::LoseLife {
                    player: target_player(),
                    amount: Amount::X,
                },
                &[TargetSpec::player()],
            ),
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        mana_value_at_most_x(),
                    ]),
                )],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FEAR)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::up_to_x(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                )],
            ),
        ],
    ))])
    .card();
