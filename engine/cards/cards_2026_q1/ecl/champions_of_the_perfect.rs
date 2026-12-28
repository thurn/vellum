// Generated from the card store by `just card header`: notes go below the end marker.
//! Champions of the Perfect {3}{G}
//! Creature — Elf Warrior, 6/6
//!
//! As an additional cost to cast this spell, behold an Elf and exile it. (Exile an Elf you control
//! or an Elf card from your hand.)
//! Whenever you cast a creature spell, draw a card.
//! When this creature leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionsOfThePerfect
    .additional_cost(&[CostPart::behold_and_exile(&Filter::Subtype(Subtype::Elf))])
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&draw(you(), 1)),
        when_leaves(&return_to_hand(exiled_with_this())),
    ])
    .card();
