// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Spiritualist {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Whenever a Cleric creature you control becomes the target of a spell or ability, it gets +0/+2
//! until end of turn.
// End of the generated card header.
// Provisional (unread a8aa65ebd4b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTarget,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Cleric),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DaruSpiritualist
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
