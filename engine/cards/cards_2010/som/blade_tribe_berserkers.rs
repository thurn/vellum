// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade-Tribe Berserkers {3}{R}
//! Creature — Human Berserker, 3/3
//!
//! Metalcraft — When this creature enters, if you control three or more artifacts, this creature
//! gets +3/+3 and gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 4b6bfc708106, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeTribeBerserkers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
