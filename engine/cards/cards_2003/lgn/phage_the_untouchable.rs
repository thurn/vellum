// Generated from the card store by `just card header`: notes go below the end marker.
//! Phage the Untouchable {3}{B}{B}{B}{B}
//! Legendary Creature — Avatar Minion, 4/4
//!
//! When Phage enters, if you didn't cast it from your hand, you lose the game.
//! Whenever Phage deals combat damage to a creature, destroy that creature. It can't be
//! regenerated.
//! Whenever Phage deals combat damage to a player, that player loses the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhageTheUntouchable
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Not(&Condition::CastFrom(
                Objects::This,
                Zone::Hand,
            )))
            .effect(&lose_game(you())),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&destroy_without_regeneration(that_card())),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&lose_game(that_player())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
