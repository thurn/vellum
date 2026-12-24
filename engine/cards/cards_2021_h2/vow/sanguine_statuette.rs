// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Statuette {1}{R}
//! Artifact
//!
//! When this artifact enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a
//! card, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Blood token, you may have this artifact become a 3/3 Vampire artifact
//! creature with haste until end of turn.
// End of the generated card header.
// Provisional (unread 6a216d7fef01, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Blood),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::SanguineStatuette
    .abilities(&[
        when_enters(&create_tokens(you(), &BLOOD, 1)),
        Ability::triggered(&TRIGGER_0).effect(&may(
            you(),
            &modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Vampire),
                ],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .card()
    .creating(&[&BLOOD]);
