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
            Effect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            },
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CELEBRANT: &str = Card::CombatCelebrant;
    const WATCHING: &str = Card::AlwaysWatching;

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
    ];
}
