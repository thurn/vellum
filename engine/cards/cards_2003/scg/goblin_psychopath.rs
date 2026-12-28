// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Psychopath {3}{R}
//! Creature — Goblin Mutant, 5/5
//!
//! Whenever this creature attacks or blocks, flip a coin. If you lose the flip, the next time it
//! would deal combat damage this turn, it deals that damage to you instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The one instruction of its attacking and its blocking.
static MISHAP: Effect = sequence(&[
    flip_coin(you()),
    if_then(
        if_you_lose_the_flip(),
        &redirect_next_combat_damage_by_this(Recipients::Players(Players::You)),
    ),
]);

pub static CARD: CardDef = Printed::GoblinPsychopath
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&MISHAP),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&MISHAP)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("After a lost flip its combat damage is dealt to its controller")
            .seed(4)
            .battlefield(P0, &[Card::GoblinPsychopath])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GoblinPsychopath),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(15),
                THEM.life(20),
            ]),
        Scenario::new("After a won flip its combat damage is dealt as usual")
            .seed(0)
            .battlefield(P0, &[Card::GoblinPsychopath])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GoblinPsychopath),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.life(15),
            ]),
    ];
}
