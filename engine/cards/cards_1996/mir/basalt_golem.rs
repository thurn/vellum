// Generated from the card store by `just card header`: notes go below the end marker.
//! Basalt Golem {5}
//! Artifact Creature — Golem, 2/4
//!
//! This creature can't be blocked by artifact creatures.
//! Whenever this creature becomes blocked by a creature, that creature's controller sacrifices it
//! at end of combat. If the player does, they create a 0/2 colorless Wall artifact creature token
//! with defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WALL: CardDef = Token::WallTokenC.keywords(Keywords::DEFENDER).card();
const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);
const CREATURE: Filter = Filter::Types(Types::CREATURE);

pub static CARD: CardDef = Printed::BasaltGolem
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::Matching(&ARTIFACT))),
        Ability::triggered(&const { Trigger::becomes_blocked_by(&CREATURE) })
            .effect(&delay_with(2, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sequence(&[
                sacrifice(Objects::Carried),
                if_then(
                    Condition::Did,
                    &create_tokens(Players::SacrificedThisWay, &WALL, 1),
                ),
            ])),
    ])
    .card()
    .creating(&[&WALL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
