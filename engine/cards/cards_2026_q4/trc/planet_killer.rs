// Generated from the card store by `just card header`: notes go below the end marker.
//! Planet Killer {8}
//! Artifact Creature — Construct, 9/9
//!
//! Flying, indestructible
//! This creature attacks each combat if able.
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it for each land
//! that player controls.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanetKiller
    .keywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Types(Types::LAND),
                )),
            },
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // It counts the damaged player's three lands, not its controller's one.
        Scenario::new("counts the damaged player's lands")
            .battlefield(P0, &[Card::PlanetKiller, Card::Island])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::PostcombatMain),
                ME.pt(Card::PlanetKiller, 12, 12),
                THEM.life(11),
            ]),
    ];
}
