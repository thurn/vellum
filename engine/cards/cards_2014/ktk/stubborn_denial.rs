// Generated from the card store by `just card header`: notes go below the end marker.
//! Stubborn Denial {U}
//! Instant
//!
//! Counter target noncreature spell unless its controller pays {1}.
//! Ferocious — If you control a creature with power 4 or greater, counter that spell instead.
// End of the generated card header.
// Provisional (unread 386c051fd881, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StubbornDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &counter(target()),
            &unless_its_controller_pays(&counter(target()), mana("{1}")),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Spell)),
    ])])
    .flavor_words(&[FlavorWord::instead_if(0, "Ferocious")])
    .card();
