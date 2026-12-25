// Generated from the card store by `just card header`: notes go below the end marker.
//! Livaan, Cultist of Tiamat {2}{R}
//! Legendary Creature — Dragon Shaman, 1/3
//!
//! Whenever you cast a noncreature spell, target creature gets +X/+0 until end of turn, where X is
//! that spell's mana value.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (unread a0201ab64599, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivaanCultistOfTiamat
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(Objects::TriggeredOn),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
