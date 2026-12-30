// Generated from the card store by `just card header`: notes go below the end marker.
//! Coercive Portal {4}
//! Artifact
//!
//! Will of the council — At the beginning of your upkeep, starting with you, each player votes for
//! carnage or homage. If carnage gets more votes, sacrifice this artifact and destroy all nonland
//! permanents. If homage gets more votes or the vote is tied, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARNAGE: Amount = Amount::Votes(0);
const HOMAGE: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::CoercivePortal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&Effect::vote(
            &["carnage", "homage"],
            &if_else(
                Condition::Compare(CARNAGE, Comparison::MoreThan, HOMAGE),
                &sequence(&[sacrifice(this()), destroy(permanents(nonland()))]),
                &draw(you(), 1),
            ),
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
