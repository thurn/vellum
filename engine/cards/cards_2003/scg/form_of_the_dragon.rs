// Generated from the card store by `just card header`: notes go below the end marker.
//! Form of the Dragon {4}{R}{R}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, this enchantment deals 5 damage to any target.
//! At the beginning of each end step, your life total becomes 5.
//! Creatures without flying can't attack you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FormOfTheDragon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(5)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&set_life(you(), Amount::Fixed(5))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYou(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            }),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Form of the Dragon deals 5, sets life to 5, and bars ground attackers")
            .battlefield(P0, &[Card::FormOfTheDragon])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                ME.life(5),
                THEM.passes(),
                // On P1's turn, only the flier can attack P0.
                THEM.attacks_with(Prop::Flier),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(2),
                THEM.passes(),
                // Turn 2 end step sets P0's life back to 5; turn 3 upkeep deals 5 to P1.
                ME.targets_player(THEM),
                advance_to(3, TurnStep::PrecombatMain),
                ME.life(5),
                THEM.life(15),
            ]),
        Scenario::new("Creatures without flying can still attack your planeswalker")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::FormOfTheDragon, Prop::Planeswalker])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
    ];
}
