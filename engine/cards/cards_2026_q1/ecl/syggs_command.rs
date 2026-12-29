// Generated from the card store by `just card header`: notes go below the end marker.
//! Sygg's Command {1}{W}{U}
//! Kindred Sorcery — Merfolk
//!
//! Choose two —
//! • Create a token that's a copy of target Merfolk you control.
//! • Creatures target player controls gain lifelink until end of turn.
//! • Target player draws a card.
//! • Tap target creature. Put a stun counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyggsCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &create_copy(you(), target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Merfolk),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &modify(
                    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::player()],
            ),
            Mode::new(&draw(target_player(), 1), &[TargetSpec::player()]),
            Mode::new(
                &sequence(&[
                    Effect::Tap(target()),
                    add_counters(target(), CounterKind::Stun, 1),
                ]),
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
