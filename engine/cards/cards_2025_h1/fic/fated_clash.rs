// Generated from the card store by `just card header`: notes go below the end marker.
//! Fated Clash {3}{W}{W}
//! Sorcery
//!
//! You may cast this spell as though it had flash if a creature is attacking and a creature is
//! blocking.
//! Target creature you control and target creature an opponent controls each gain indestructible
//! until end of turn. Then destroy all creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKING: Objects = permanents(Filter::All(&[creature(), Filter::Attacking]));
static BLOCKING: Objects = permanents(Filter::All(&[creature(), Filter::Blocking]));

/// "If a creature is attacking and a creature is blocking".
static IN_COMBAT: Condition = Condition::All(&[exists(&ATTACKING), exists(&BLOCKING)]);

const INDESTRUCTIBLE: &[Modification] = &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)];

pub static CARD: CardDef = Printed::FatedClash
    .flash_if(&IN_COMBAT)
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            modify(target(), INDESTRUCTIBLE, Duration::EndOfTurn),
            modify(nth_target(1), INDESTRUCTIBLE, Duration::EndOfTurn),
            destroy(permanents(creature())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLASH: &str = Card::FatedClash;
    const MINE: &str = Prop::Vanilla;
    const THEIRS: &str = Prop::GreenCreature;
    const OTHER: &str = Prop::Flier;
    const LANDS_AND_MINE: &[&str] = &[
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        MINE,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Each target survives, and every other creature is destroyed, attacking or not.
        Scenario::new("Fated Clash cast after blocks spares only its two targets")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, LANDS_AND_MINE)
            .battlefield(P1, &[THEIRS, OTHER])
            .hand(P0, &[CLASH])
            .actions(&[
                THEM.attacks_with(THEIRS),
                THEM.done_attacking(),
                ME.chooses(DecisionKind::Blocker, MINE),
                ME.casts(CLASH),
                ME.targets(THEIRS),
                ME.controls(MINE, 1),
                THEM.controls(THEIRS, 1),
                THEM.has(Zone::Graveyard, OTHER, 1),
            ]),
    ];
}
