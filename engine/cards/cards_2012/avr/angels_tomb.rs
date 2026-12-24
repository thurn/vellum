// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel's Tomb {3}
//! Artifact
//!
//! Whenever a creature you control enters, you may have this artifact become a 3/3 white Angel
//! artifact creature with flying until end of turn.
// End of the generated card header.
// Provisional (unread c3dc8c94a75f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AngelsTomb
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::WHITE),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Angel),
            ],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
