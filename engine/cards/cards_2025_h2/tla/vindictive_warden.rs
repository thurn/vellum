// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Warden {2}{B/R}
//! Creature — Human Soldier, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! {3}: This creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VindictiveWarden
    .keywords(Keywords::MENACE)
    .abilities(&[
        firebending(1),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WARDEN: &str = Card::VindictiveWarden;

    /// Attacking with Vindictive Warden puts firebending 1 on the stack, which adds nothing until
    /// it resolves. Its {R} is still in the pool after combat damage and gone once combat ends.
    const FIREBENDING: Scenario = Scenario::new("firebending adds red mana until combat ends")
        .battlefield(P0, &[WARDEN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            ME.mana(ManaColor::Red, 0),
            Resolve,
            ME.mana(ManaColor::Red, 1),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(18),
            ME.mana(ManaColor::Red, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.mana(ManaColor::Red, 0),
        ]);

    pub const SCENARIOS: &[Scenario] = &[FIREBENDING];
}
