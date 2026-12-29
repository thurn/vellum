// Generated from the card store by `just card header`: notes go below the end marker.
//! Maular, the Next Evolution {5}{G}{G}
//! Legendary Creature — Dinosaur Mutant, 10/10
//!
//! Rulebreaker — A deck with this commander can have creature cards with mana value 7 or greater of
//! any color identity and any basic land cards.
//! Whenever a creature you control with mana value 7 or greater attacks, double its power and
//! toughness until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        mana_value_at_least(7),
    ])),
);

pub static CARD: CardDef = Printed::MaularTheNextEvolution
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(
            Rulebreaker::CreaturesMvAtLeastAndBasicLands(7),
        )),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
