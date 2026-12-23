// Generated from the card store by `just card header`: notes go below the end marker.
//! Doctor Octopus, Master Planner {5}{U}{B}
//! Legendary Creature — Human Scientist Villain, 4/8
//!
//! Other Villains you control get +2/+2.
//! Your maximum hand size is eight.
//! At the beginning of your end step, if you have fewer than eight cards in hand, draw cards equal
//! to the difference.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards in your hand.
const HAND: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::You,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::DoctorOctopusMasterPlanner
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Villain),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(8)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                HAND,
                Comparison::LessThan,
                Amount::Fixed(8),
            ))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Difference(&Amount::Fixed(8), &HAND),
            }),
    ])
    .card();
