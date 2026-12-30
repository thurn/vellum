// Generated from the card store by `just card header`: notes go below the end marker.
//! Guan Yu, Sainted Warrior {3}{W}{W}
//! Legendary Creature — Human Soldier Warrior, 3/5
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! When Guan Yu is put into your graveyard from the battlefield, you may shuffle Guan Yu into your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuanYuSaintedWarrior
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::triggered(
        &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
    )
    .effect(&may(you(), &shuffle_into(you(), that_card())))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
