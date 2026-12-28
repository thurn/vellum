// Generated from the card store by `just card header`: notes go below the end marker.
//! Encounter the Unknown {1}{R}{R}
//! Instant
//!
//! Choose one —
//! • Come in Peace — Exile the top two cards of your library. Until the end of your next turn, you
//! may play those cards.
//! • Shoot to Kill — Encounter the Unknown deals 2 damage to each creature and each player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EncounterTheUnknown
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                exile(top_of_library(&you(), 2)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
            &[],
        )
        .costed(ManaCost::NONE, Some("Come in Peace")),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(2),
            },
            &[],
        )
        .costed(ManaCost::NONE, Some("Shoot to Kill")),
    ]))])
    .card();
