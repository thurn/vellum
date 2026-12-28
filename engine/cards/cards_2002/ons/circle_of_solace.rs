// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Solace {3}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! {1}{W}: The next time a creature of the chosen type would deal damage to you this turn, prevent
//! that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfSolace
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&prevent_next_time_from(
            &Filter::CREATURE_OF_THE_CHOSEN_TYPE,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the damage of an attacker of the chosen type is prevented")
                .interaction(&[Card::MoggFanatic])
                .battlefield(P0, &[Card::Plains; 6])
                .hand(P0, &[Card::CircleOfSolace])
                .battlefield(P1, &[Card::MoggFanatic, Card::GrizzlyBears])
                .actions(&[
                    ME.casts(Card::CircleOfSolace),
                    Resolve,
                    ME.chooses_named("Goblin"),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    ME.activates(Card::CircleOfSolace, 1),
                    Resolve,
                    THEM.passes(),
                    THEM.attacks_with(Card::MoggFanatic),
                    THEM.attacks_with(Card::GrizzlyBears),
                    THEM.passes(),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(18),
                ]),
        ];
}
