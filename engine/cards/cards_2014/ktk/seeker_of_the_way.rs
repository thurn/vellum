// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker of the Way {1}{W}
//! Creature — Human Warrior, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever you cast a noncreature spell, this creature gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread f4121d55481e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekerOfTheWay
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
