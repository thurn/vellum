// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Fire Artisan {2}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! Whenever one or more loyalty counters are removed from Chandra, she deals that much damage to
//! target opponent or planeswalker.
//! +1: Exile the top card of your library. You may play it this turn.
//! −7: Exile the top seven cards of your library. You may play them this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject};

pub static CARD: CardDef = Printed::ChandraFireArtisan
    .abilities(&[
        Ability::triggered(&Trigger::counters_removed(
            CounterKind::Loyalty,
            Subject::This,
        ))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Carried,
        }),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            exile(top_of_library(&you(), 7)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
        Wording::of(2).refers(&[(0, Reference::It)]),
    ])
    .card();
