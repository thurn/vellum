// Generated from the card store by `just card header`: notes go below the end marker.
//! Spot, Felis catus {2}{W}
//! Legendary Creature — Cat, 1/1
//!
//! Whenever Spot or another nontoken legendary permanent you control enters, create a Food token.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! {4}, Sacrifice a Food: Destroy target artifact.
// End of the generated card header.
// Phase draft 97a5093f7874: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::SpotFelisCatus
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target())),
    ])
    .card()
    .creating(&[&FOOD]);
