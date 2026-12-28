// Generated from the card store by `just card header`: notes go below the end marker.
//! Radagast of Rhosgobel {2}{G}{G}
//! Legendary Creature — Avatar Wizard, 2/5
//!
//! The first creature spell you cast each turn costs {2} less to cast and can be cast as though it
//! had flash.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadagastOfRhosgobel
    .abilities(&[
        Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            creature(),
            SpellCost::Less(2),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(creature()),
            when: When::AsInstant,
        })
        .only_if(&Condition::Not(&Condition::CastSpellThisTurn(
            Players::You,
            &creature(),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RADAGAST: &str = Card::RadagastOfRhosgobel;
    const FOREST: &str = Card::Forest;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Only the first creature spell of a turn costs less and can be cast in combat",
        )
        .hand(P0, &[BEARS, BEARS])
        .battlefield(P0, &[RADAGAST, FOREST, FOREST, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            // Pass, or cast either of two equal cards.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(BEARS),
            ME.tapped(FOREST, 1),
            // The spell has been cast, so it was the first though it hasn't resolved.
            ME.deciding(DecisionKind::Priority, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.deciding(DecisionKind::Priority, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BEARS),
            ME.tapped(FOREST, 3),
        ]),
        Scenario::new("Radagast was itself the first creature spell of the turn it was cast")
            .hand(P0, &[RADAGAST, BEARS])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
            .actions(&[
                ME.casts(RADAGAST),
                Resolve,
                ME.tapped(FOREST, 4),
                // One Forest can't pay for the next creature spell, which costs its full {1}{G}.
                ME.deciding(DecisionKind::Priority, 1),
            ]),
    ];
}
