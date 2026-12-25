// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Malcator {2}{U}
//! Artifact
//!
//! When this artifact enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! Whenever another artifact you control enters, this artifact becomes a 4/4 Phyrexian Eye artifact
//! creature until end of turn.
// End of the generated card header.
// Provisional (unread af3fb46e1aea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EyeOfMalcator
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Phyrexian),
                Modification::AddSubtype(Subtype::Eye),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
