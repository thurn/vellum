// Generated from the card store by `just card header`: notes go below the end marker.
//! Boughside Wanderers {4}{G}{G}
//! Creature — Elf Scout, 4/4
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a
//! permanent card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 0fc0d58a30f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BoughsideWanderers
    .abilities(&[
        when_enters(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::PERMANENT))),
            LibraryOrder::Random,
        )),
        Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
