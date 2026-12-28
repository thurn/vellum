// Generated from the card store by `just card header`: notes go below the end marker.
//! Hum of the Radix {2}{G}{G}
//! Enchantment
//!
//! Each artifact spell costs {1} more to cast for each artifact its controller controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARTIFACTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::HumOfTheRadix
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Types(Types::ARTIFACT),
        SpellCost::MoreBy(&ARTIFACTS),
    ))])
    .card();
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HUM: &str = Card::HumOfTheRadix;
    const THOPTER: &str = Card::Ornithopter;
    const RELIC: &str = Prop::Artifact;

    pub const SCENARIOS: &[Scenario] = &[
        // P1 has one artifact and P0 has three, so only a count of the caster's own
        // artifacts lets one Forest pay for P1's spell.
        Scenario::new("the increase counts the artifacts of the spell's controller")
            .battlefield(P0, &[HUM, RELIC, RELIC, RELIC])
            .battlefield(P1, &[RELIC, Card::Forest])
            .hand(P1, &[THOPTER])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(THOPTER),
                THEM.tapped(Card::Forest, 1),
                Resolve,
                THEM.has(Zone::Battlefield, THOPTER, 1),
            ]),
    ];
}
