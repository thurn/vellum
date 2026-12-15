// Generated from the card store by `just card header`: notes go below the end marker.
//! Archetype of Courage {1}{W}{W}
//! Enchantment Creature — Human Soldier, 2/2
//!
//! Creatures you control have first strike.
//! Creatures your opponents control lose first strike and can't have or gain first strike.
// End of the generated card header.

use crate::prelude::*;

const OPPONENTS_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::ArchetypeOfCourage
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(OPPONENTS_CREATURES),
            condition: None,
            modifications: &[
                Modification::LoseKeywords(Keywords::FIRST_STRIKE),
                Modification::CantHaveKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHETYPE: &str = Card::ArchetypeOfCourage;
    /// A 2/1 with first strike.
    const KNIGHT: &str = Card::YouthfulKnight;
    const ASSAULT: &str = Card::CoordinatedAssault;

    pub const SCENARIOS: &[Scenario] = &[
        // Archetype has first strike from its own first ability and the Knight has lost its
        // own, so the Knight dies in the first-strike damage step before it deals damage.
        Scenario::new("Archetype of Courage kills a blocking first striker before it strikes")
            .interaction(&[KNIGHT])
            .battlefield(P0, &[ARCHETYPE])
            .battlefield(P1, &[KNIGHT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ARCHETYPE),
                THEM.chooses(DecisionKind::Blocker, KNIGHT),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, KNIGHT, 1),
                ME.has(Zone::Battlefield, ARCHETYPE, 1),
            ]),
        // "Can't have or gain first strike" wins over a grant with a later timestamp: the
        // Knight gets +1/+0 from Coordinated Assault but not first strike, so it still dies
        // first. With first strike, its 3 damage would kill Archetype at the same time.
        Scenario::new("A first strike granted after Archetype of Courage does nothing")
            .interaction(&[KNIGHT, ASSAULT])
            .battlefield(P0, &[ARCHETYPE])
            .battlefield(P1, &[KNIGHT, Card::Mountain])
            .hand(P1, &[ASSAULT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(ARCHETYPE),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, KNIGHT),
                THEM.casts(ASSAULT),
                THEM.target_count(1),
                THEM.targets(KNIGHT),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, ASSAULT, 1),
                THEM.has(Zone::Graveyard, KNIGHT, 1),
                ME.has(Zone::Battlefield, ARCHETYPE, 1),
            ]),
        // The blocker keeps the power bonus. If it also gained first strike when
        // Archetype left, it would kill the Knight in the first-strike damage step.
        Scenario::new("Coordinated Assault cannot grant first strike after Archetype leaves")
            .interaction(&[KNIGHT, ASSAULT])
            .battlefield(P0, &[ARCHETYPE, KNIGHT])
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[ASSAULT, Prop::Removal])
            .actions(&[
                THEM.casts(ASSAULT),
                THEM.target_count(1),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(ARCHETYPE),
                ME.has(Zone::Hand, ARCHETYPE, 1),
                THEM.pt(Prop::Vanilla, 3, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KNIGHT),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Battlefield, KNIGHT, 1),
            ]),
        // Once Archetype leaves the battlefield, the Knight has first strike again and kills
        // the 2/1 that attacks it before that creature deals damage.
        Scenario::new("First strike returns when Archetype of Courage leaves")
            .interaction(&[KNIGHT])
            .battlefield(P0, &[ARCHETYPE, Prop::Vanilla])
            .battlefield(P1, &[KNIGHT, Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(ARCHETYPE),
                ME.has(Zone::Hand, ARCHETYPE, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, KNIGHT),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Battlefield, KNIGHT, 1),
            ]),
    ];
}
