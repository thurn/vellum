// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakashima's Student {2}{U}{U}
//! Creature — Human Ninja, 0/0
//!
//! Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! You may have this creature enter as a copy of any creature on the battlefield, except it's a
//! Ninja in addition to its other creature types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SakashimasStudent
    .abilities(&[
        Ability::ninjutsu(mana("{1}{U}")),
        Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::CREATURE),
            Some(ExceptIx::new(0)),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Ninja)])])
    .card();
