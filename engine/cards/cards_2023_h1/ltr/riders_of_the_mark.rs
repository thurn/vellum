// Generated from the card store by `just card header`: notes go below the end marker.
//! Riders of the Mark {6}{R}
//! Creature — Human Knight, 7/4
//!
//! Affinity for Humans (This spell costs {1} less to cast for each Human you control.)
//! Trample, haste
//! At the beginning of your end step, if this creature attacked this turn, return it to its owner's
//! hand. If you do, create a number of 1/1 white Human Soldier creature tokens equal to its
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::RidersOfTheMark
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ])),
        ))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Is(Objects::This, Filter::AttackedThisTurn))
            .effect(&sequence(&[
                return_to_hand(this()),
                if_then(
                    Condition::Did,
                    &Effect::CreateTokens {
                        player: you(),
                        token: &HUMAN_SOLDIER,
                        count: Amount::Toughness(Objects::This),
                        arrival: Arrival::NONE,
                    },
                ),
            ])),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
