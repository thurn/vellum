// Generated from the card store by `just card header`: notes go below the end marker.
//! Rot Hulk {5}{B}{B}
//! Creature — Zombie, 5/5
//!
//! Menace
//! When this creature enters, return up to X target Zombie cards from your graveyard to the
//! battlefield, where X is the number of opponents you have.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT_COUNT: Amount = Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[]));

pub static CARD: CardDef = Printed::RotHulk
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&put_onto_battlefield(&onto_battlefield(target()))).target(
            &TargetSpec::up_to_amount(
                &OPPONENT_COUNT,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Owned(&Players::You),
                ]),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
