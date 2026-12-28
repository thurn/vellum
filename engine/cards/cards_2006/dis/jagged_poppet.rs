// Generated from the card store by `just card header`: notes go below the end marker.
//! Jagged Poppet {1}{B}{R}
//! Creature — Ogre Warrior, 3/4
//!
//! Whenever this creature is dealt damage, discard that many cards.
//! Hellbent — Whenever this creature deals combat damage to a player, if you have no cards in hand,
//! that player discards cards equal to the damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_CARDS: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::JaggedPoppet
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::Discard {
            player: you(),
            count: Amount::Carried,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&NO_CARDS)
            .effect(&Effect::Discard {
                player: that_player(),
                count: Amount::Carried,
            }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Hellbent")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
