// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Rector {3}{W}
//! Creature — Human Cleric, 1/2
//!
//! When this creature dies, you may exile it. If you do, search your library for an enchantment
//! card, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 074819afd060, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademyRector
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
        if_then(
            Condition::Did,
            &search(
                you(),
                Filter::Types(Types::ENCHANTMENT),
                Found::ThatCardOntoBattlefield,
            ),
        ),
    ]))])
    .card();
