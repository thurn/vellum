// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan Stormsinger {R}
//! Creature — Human Shaman, 1/1
//!
//! Haste
//! Megamorph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread f318617f8465, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KolaghanStormsinger
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{R}")))])
    .card();
