// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Crucible {4}{G}{U}
//! Enchantment
//!
//! At the beginning of your first main phase, add four mana in any combination of colors.
//! Whenever you cast a noncreature spell, you may copy it. You may choose new targets for the copy.
//! Do this only once each turn. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmicCrucible
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &Effect::Mana(ManaGain::InAnyCombination {
                player: you(),
                amount: Amount::Fixed(4),
                colors: Colors::ALL,
            }),
        ),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .do_only_once_each_turn()
            .effect(&may(you(), &copy_spell(Objects::TriggeredOn))),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
