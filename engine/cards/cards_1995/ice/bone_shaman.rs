// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Shaman {2}{R}{R}
//! Creature — Giant Shaman, 3/3
//!
//! {B}: Until end of turn, this creature gains "Creatures dealt damage by this creature this turn
//! can't be regenerated this turn."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneShaman
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))],
    )
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Regenerate(permanents(Filter::All(&[
            creature(),
            Filter::DealtDamageByThisThisTurn,
        ]))),
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAMAN: &str = Card::BoneShaman;
    const WALL: &str = Card::WallOfBone;
    const PINGER: &str = Card::ProdigalSorcerer;

    pub const SCENARIOS: &[Scenario] = &[
        // Damage dealt before the ability resolved counts, and a shield made afterwards doesn't
        // save the Wall.
        Scenario::new(
            "Bone Shaman stops a creature it damaged earlier in the turn from regenerating",
        )
        .interaction(&[WALL, PINGER])
        .battlefield(P0, &[SHAMAN, PINGER, Card::Swamp])
        .battlefield(P1, &[WALL, Card::Swamp])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(SHAMAN),
            ME.passes(),
            THEM.passes(),
            THEM.chooses(DecisionKind::Blocker, WALL),
            advance_to(1, TurnStep::CombatDamage),
            ME.activates(SHAMAN, 0),
            Resolve,
            ME.passes(),
            THEM.activates(WALL, 0),
            Resolve,
            ME.activates(PINGER, 0),
            ME.targets(WALL),
            Resolve,
            THEM.has(Zone::Graveyard, WALL, 1),
        ]),
        // The Shaman dealt this Wall no damage.
        Scenario::new("Bone Shaman lets a creature that something else damaged regenerate")
            .interaction(&[WALL, PINGER])
            .battlefield(P0, &[SHAMAN, PINGER, PINGER, PINGER, PINGER, Card::Swamp])
            .battlefield(P1, &[WALL, Card::Swamp])
            .actions(&[
                ME.activates(SHAMAN, 0),
                Resolve,
                ME.passes(),
                THEM.activates(WALL, 0),
                Resolve,
                ME.activates(PINGER, 0),
                ME.targets(WALL),
                Resolve,
                ME.activates(PINGER, 0),
                ME.targets(WALL),
                Resolve,
                ME.activates(PINGER, 0),
                ME.targets(WALL),
                Resolve,
                ME.activates(PINGER, 0),
                ME.targets(WALL),
                Resolve,
                THEM.has(Zone::Battlefield, WALL, 1),
                THEM.tapped(WALL, 1),
            ]),
        // The ability is the Shaman's own, so it says nothing once the Shaman has left.
        Scenario::new("Bone Shaman no longer stops regeneration once it has left the battlefield")
            .interaction(&[WALL, PINGER])
            .hand(P0, &[Prop::Removal])
            .battlefield(
                P0,
                &[
                    SHAMAN,
                    PINGER,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[WALL, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(SHAMAN),
                ME.passes(),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, WALL),
                advance_to(1, TurnStep::CombatDamage),
                ME.activates(SHAMAN, 0),
                Resolve,
                ME.casts(Prop::Removal),
                ME.targets(SHAMAN),
                Resolve,
                ME.passes(),
                THEM.activates(WALL, 0),
                Resolve,
                ME.activates(PINGER, 0),
                ME.targets(WALL),
                Resolve,
                THEM.has(Zone::Battlefield, WALL, 1),
                THEM.tapped(WALL, 1),
            ]),
    ];
}
