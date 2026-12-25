// Generated from the card store by `just card header`: notes go below the end marker.
//! Reptilian Reflection {2}{R}
//! Enchantment
//!
//! Whenever you cycle a card, you may have this enchantment become a 5/4 Dinosaur creature with
//! trample and haste in addition to its other types until end of turn.
// End of the generated card header.
// Provisional (unread 275bef164eaf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReptilianReflection
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
    )
    .effect(&may(
        you(),
        &modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Dinosaur),
            ],
            Duration::EndOfTurn,
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
