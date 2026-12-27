// Generated from the card store by `just card header`: notes go below the end marker.
//! Trail of Mystery {1}{G}
//! Enchantment
//!
//! Whenever a face-down creature you control enters, you may search your library for a basic land
//! card, reveal it, put it into your hand, then shuffle.
//! Whenever a permanent you control is turned face up, if it's a creature, it gets +2/+2 until end
//! of turn.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE_DOWN_CREATURE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::FaceDown,
    ])),
);

pub static CARD: CardDef = Printed::TrailOfMystery
    .abilities(&[
        Ability::triggered(&FACE_DOWN_CREATURE).effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::TurnedFaceUp,
            vellum_card::Subject::A(Filter::Whose(&Players::You)),
        ))
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
