// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokenzan Spellblade {4}{R}
//! Creature — Ogre Samurai Shaman, 2/3
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {1}{R}: This creature gets +X/+0 until end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (unread 95ff5ee0617d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SokenzanSpellblade
    .abilities(&[
        Ability::bushido(1),
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&hand_of(&Players::You)),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
