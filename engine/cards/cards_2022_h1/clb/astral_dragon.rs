// Generated from the card store by `just card header`: notes go below the end marker.
//! Astral Dragon {6}{U}{U}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Project Image — When this creature enters, create two tokens that are copies of target
//! noncreature permanent, except they're 3/3 Dragon creatures in addition to their other types, and
//! they have flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstralDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::CREATURE,
        ))))
        .effect(&create_copies_arriving(
            you(),
            target(),
            Amount::Fixed(2),
            Some(ExceptIx::new(0)),
            &Arrival::NONE,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Project Image")])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(3, 3),
        CopyChange::AddSubtype(Subtype::Dragon),
        CopyChange::AddCardTypes(Types::CREATURE),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card();
