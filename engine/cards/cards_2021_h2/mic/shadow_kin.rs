// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Kin {3}{U}
//! Creature — Shapeshifter, 2/2
//!
//! Flash
//! At the beginning of your upkeep, each player mills three cards. You may exile a creature card
//! from among the cards milled this way. If you do, this creature becomes a copy of that card,
//! except it has this ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At the beginning of your upkeep, each player mills three cards. You may exile a creature card
/// from among the cards milled this way. If you do, this creature becomes a copy of that card,
/// except it has this ability."
const UPKEEP: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
    &sequence(&[
        mill(Players::EachPlayer, 3),
        may_choose(
            you(),
            matching(&Objects::Those, creature()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        exile(those()),
        if_then(
            if_you_do(),
            &become_copy_except(this(), those(), ExceptIx::new(0)),
        ),
    ]),
);

pub static CARD: CardDef = Printed::ShadowKin
    .keywords(Keywords::FLASH)
    .abilities(&[UPKEEP])
    .grants(&[UPKEEP])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KIN: &str = Card::ShadowKin;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // The one creature card may come from either player's three cards, and the copy keeps
        // the upkeep ability.
        Scenario::new("Shadow Kin exiles an opponent's milled creature and becomes it")
            .battlefield(P0, &[KIN])
            .library(P0, &[Card::Island; 8])
            .library(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    BEAR,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, BEAR, 1),
                ME.controls(BEAR, 1),
                ME.controls(KIN, 0),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(5, TurnStep::Upkeep),
                stack(1),
            ]),
    ];
}
