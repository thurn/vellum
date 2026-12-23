// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Embrace {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature an opponent controls. Then draw a card for each creature that died this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyEmbrace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::Draw {
                player: Players::You,
                count: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            },
        ]))])
    .card();
