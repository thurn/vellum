// Generated from the card store by `just card header`: notes go below the end marker.
//! Guac & Marshmallow Pizza {G}
//! Artifact — Food
//!
//! Flash
//! When this artifact enters, target creature gets +2/+2 until end of turn. Untap it.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Provisional (unread 1dc9367d8e5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuacMarshmallowPizza
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
            ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
