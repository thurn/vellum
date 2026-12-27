// Generated from the card store by `just card header`: notes go below the end marker.
//! Godhunter Octopus {5}{U}
//! Creature — Octopus, 5/5
//!
//! This creature can't attack unless defending player controls an enchantment or an enchanted
//! permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodhunterOctopus
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::AnyOf(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Enchanted { ours: false },
            ]),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OCTOPUS: &str = Card::GodhunterOctopus;

    pub const SCENARIOS: &[Scenario] = &[
        // The defending player controls no enchantment, only a land that P0's Wild Growth
        // enchants.
        Scenario::new("an enchanted land of the defending player lets Godhunter Octopus attack")
            .interaction(&[Card::WildGrowth])
            .battlefield(P0, &[OCTOPUS, Card::Forest])
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[Card::WildGrowth])
            .actions(&[
                ME.casts(Card::WildGrowth),
                ME.targets(Card::Island),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OCTOPUS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
            ]),
    ];
}
