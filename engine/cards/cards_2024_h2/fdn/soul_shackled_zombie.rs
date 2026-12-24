// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul-Shackled Zombie {3}{B}
//! Creature — Zombie, 4/2
//!
//! When this creature enters, exile up to two target cards from a single graveyard. If at least one
//! creature card was exiled this way, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At least one creature card was exiled this way."
static EXILED_CREATURES: Objects = Objects::Matching(&Objects::Those, creature());

pub static CARD: CardDef = Printed::SoulShackledZombie
    .abilities(&[when_enters(&sequence(&[
        exile(target()),
        if_then(
            exists(&EXILED_CREATURES),
            &sequence(&[
                Effect::LoseLife {
                    player: Players::EachOpponent,
                    amount: Amount::Fixed(2),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Fixed(2),
                },
            ]),
        ),
    ]))
    .target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner())])
    .card();
