// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Workshop
//! Land — Urza's
//!
//! {T}: Add {C}.
//! Metalcraft — {T}: Add {C} for each Urza's land you control. Activate only if you control three
//! or more artifacts.
// End of the generated card header.
// Provisional (unread 4922292bf64d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasWorkshop
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Subtype(Subtype::Urzas),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        )
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Metalcraft")])
    .card();
