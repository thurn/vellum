// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazandu Mammoth {1}{G}{G}
//! Creature — Elephant, 3/3
//!
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
//!
//! Kazandu Valley
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 022e5506147a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::KazanduMammoth,
    PrintedShape::KazanduMammoth,
    &[
        Printed::KazanduMammoth.abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        )]),
        Printed::KazanduValley.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
