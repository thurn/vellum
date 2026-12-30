// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark, the Thumbless {1}{R}
//! Legendary Creature — Goblin Wizard, 2/2
//!
//! Whenever you cast an instant or sorcery spell, flip a coin. If you lose the flip, return that
//! spell to its owner's hand. If you win the flip, copy that spell, and you may choose new targets
//! for the copy.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrarkTheThumbless
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                flip_coin(you()),
                if_else(
                    if_you_lose_the_flip(),
                    &return_to_hand(that_card()),
                    &copy_spell(Objects::TriggeredOn),
                ),
            ],
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::And])
        .refers(&[
            (0, Reference::That(ReferenceNoun::Spell)),
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Spell)),
        ])])
    .card();
