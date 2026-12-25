// Generated from the card store by `just card header`: notes go below the end marker.
//! Displacer Kitten {3}{U}
//! Creature — Cat Beast, 2/2
//!
//! Avoidance — Whenever you cast a noncreature spell, exile up to one target nonland permanent you
//! control, then return that card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread 90bfd7ccb834, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisplacerKitten
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Avoidance")])
    .card();
