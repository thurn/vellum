// Generated from the card store by `just card header`: notes go below the end marker.
//! Mole Module {5}
//! Artifact — Vehicle, 6/6
//!
//! Menace
//! Whenever this Vehicle deals combat damage to a player, mill four cards. You may put a permanent
//! card from among them onto the battlefield.
//! Crew 2
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoleModule
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            mill(you(), 4),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
        Ability::crew(2),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MODULE: &str = Card::MoleModule;
    const BEARS: &str = Card::GrizzlyBears;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a milled permanent card may be left in the graveyard")
            .battlefield(P0, &[MODULE, BEARS])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .actions(&[
                ME.activates(MODULE, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MODULE),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.no(),
                ME.controls(FOREST, 0),
                ME.has(Zone::Graveyard, FOREST, 4),
            ]),
        Scenario::new("an empty library mills and puts nothing")
            .battlefield(P0, &[MODULE, BEARS])
            .library(P0, &[])
            .actions(&[
                ME.activates(MODULE, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MODULE),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(14),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
    ];
}
