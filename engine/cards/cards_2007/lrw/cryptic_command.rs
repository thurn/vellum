// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Command {1}{U}{U}{U}
//! Instant
//!
//! Choose two —
//! • Counter target spell.
//! • Return target permanent to its owner's hand.
//! • Tap all creatures your opponents control.
//! • Draw a card.
// End of the generated card header.
// Phase draft 4d95bb5a5c1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(&counter(target()), &[TargetSpec::spell()]),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
            ),
            Mode::new(
                &Effect::Tap(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                &[],
            ),
            Mode::new(&draw(you(), 1), &[]),
        ],
    ))])
    .card();
