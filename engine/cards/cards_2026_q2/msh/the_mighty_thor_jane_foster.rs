// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mighty Thor, Jane Foster {1}{W}{U}
//! Legendary Creature — Human God Hero, 3/3
//!
//! Flying
//! Whenever The Mighty Thor attacks, exile up to one target nontoken artifact or creature, then
//! return that card to the battlefield tapped under its owner's control.
//! Whenever an Equipment you control enters, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TheMightyThorJaneFoster
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Not(&Filter::Token),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ])),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
