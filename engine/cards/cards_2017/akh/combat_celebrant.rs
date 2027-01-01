// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Celebrant {2}{R}
//! Creature — Human Warrior, 4/1
//!
//! If this creature hasn't been exerted this turn, you may exert it as it attacks. When you do,
//! untap all other creatures you control and after this phase, there is an additional combat phase.
//! (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CombatCelebrant
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))).if_not_exerted_this_turn(),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            Effect::Untap(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CELEBRANT: &str = Card::CombatCelebrant;
    const WATCHING: &str = Card::AlwaysWatching;
    const STASIS: &str = Card::Stasis;

    pub const SCENARIOS: &[Scenario] = &[
        // With vigilance it attacks in both combats, and an exert question in the second would
        // be a decision the scenario does not script.
        Scenario::new("It is not offered exert again in the additional combat phase")
            .interaction(&[WATCHING])
            .battlefield(P0, &[CELEBRANT, WATCHING])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CELEBRANT),
                ME.yes(),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                ME.passes(),
                ME.attacks_with(CELEBRANT),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(10),
            ]),
        // No untap step ends the exert of turn 1, and vigilance keeps the creature untapped.
        Scenario::new("It is offered exert on a later turn though no untap step came between")
            .interaction(&[WATCHING, STASIS])
            .battlefield(P0, &[CELEBRANT, WATCHING])
            .battlefield(P1, &[STASIS, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CELEBRANT),
                ME.yes(),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CELEBRANT),
                ME.yes(),
                Resolve,
                advance_to(3, TurnStep::EndOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(10),
            ]),
    ];
}
