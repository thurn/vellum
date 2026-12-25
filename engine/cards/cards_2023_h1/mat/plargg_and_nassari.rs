// Generated from the card store by `just card header`: notes go below the end marker.
//! Plargg and Nassari {3}{R}{R}
//! Legendary Creature — Orc Efreet, 5/4
//!
//! At the beginning of your upkeep, each player exiles cards from the top of their library until
//! they exile a nonland card. An opponent chooses a nonland card exiled this way. You may cast up
//! to two spells from among the other cards exiled this way without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = Objects::ExiledThisWay;
const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::PlarggAndNassari
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            for_each_player(
                Players::EachPlayer,
                &Effect::ExileUntil {
                    player: Players::ThatPlayer,
                    matching: ExileMatch::Card {
                        filter: NONLAND,
                        below: None,
                    },
                    when_found: &Effect::NOTHING,
                },
            ),
            choose(
                Players::EachOpponent,
                matching(&EXILED, NONLAND),
                Prompt::new(Purpose::Choose).most(1),
            ),
            may_cast_up_to_free(you(), except_those(&EXILED), 2),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Plargg and Nassari casts the nonland card the opponent did not choose for free",
    )
    .at(2, P1, TurnStep::End)
    .battlefield(P0, &[Card::PlarggAndNassari])
    .library(P0, &[Prop::Vanilla, Card::Island, Card::Island])
    .library(P1, &[Prop::GreenCreature, Card::Island, Card::Island])
    .actions(&[
        advance_to(3, TurnStep::Upkeep),
        Resolve,
        THEM.chooses(DecisionKind::ChooseObject, Prop::GreenCreature),
        ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
        Resolve,
        ME.controls(Prop::Vanilla, 1),
    ])];
}
