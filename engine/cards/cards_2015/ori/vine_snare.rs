// Generated from the card store by `just card header`: notes go below the end marker.
//! Vine Snare {2}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn by creatures with power 4 or less.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineSnare
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Permanents(permanents(Filter::All(&[creature(), power_at_most(4)]))),
        Prevention::All,
        None,
        PreventSide::By,
        true,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNARE: &str = Card::VineSnare;
    const LIONS: &str = Card::SavannahLions;
    const WURM: &str = Card::CrawWurm;
    const GROWTH: &str = Card::GiantGrowth;
    const SHRINK: &str = Card::Disfigure;
    const GOBLIN: &str = Card::RagingGoblin;
    const ACE: &str = Card::FencingAce;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[SNARE])
        .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("Vine Snare covers a creature that enters later and not one with power 6")
            .hand(P0, &[SNARE, GOBLIN])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    WURM,
                ],
            )
            .actions(&[
                ME.casts(SNARE),
                Resolve,
                ME.casts(GOBLIN),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GOBLIN),
                ME.attacks_with(WURM),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
        SETUP
            .titled("A creature grown above power 4 in response to Vine Snare deals its damage")
            .interaction(&[GROWTH])
            .hand(P0, &[SNARE, GROWTH])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    LIONS,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LIONS),
                ME.casts(SNARE),
                ME.casts(GROWTH),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
        SETUP
            .titled("A creature shrunk to power 4 after Vine Snare resolves deals no damage")
            .interaction(&[SHRINK])
            .hand(P1, &[SHRINK])
            .battlefield(P1, &[Card::Swamp])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest, WURM])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(WURM),
                ME.casts(SNARE),
                Resolve,
                ME.passes(),
                THEM.casts(SHRINK),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        SETUP
            .titled("Power is read again between the two combat damage steps")
            .interaction(&[GROWTH])
            .hand(P0, &[SNARE, GROWTH, GROWTH])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    ACE,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ACE),
                ME.casts(SNARE),
                Resolve,
                advance_to(1, TurnStep::FirstStrikeDamage),
                THEM.life(20),
                ME.casts(GROWTH),
                Resolve,
                ME.casts(GROWTH),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
            ]),
    ];
}
