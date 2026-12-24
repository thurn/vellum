// Generated from the card store by `just card header`: notes go below the end marker.
//! Eiganjo Exemplar {1}{W}
//! Enchantment Creature — Human Samurai, 2/1
//!
//! Whenever a Samurai or Warrior you control attacks alone, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 9dcebdef3b60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Samurai),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::EiganjoExemplar
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
