// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonsnare Prototype {U}
//! Artifact
//!
//! {T}, Tap an untapped artifact or creature you control: Add {C}.
//! Channel — {4}{U}, Discard this card: The owner of target nonland permanent puts it on their
//! choice of the top or bottom of their library.
// End of the generated card header.
// Provisional (unread 1852b52c647f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::MoonsnarePrototype
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::AnyOf(&[
                            Filter::All(&[
                                Filter::Types(Types::ARTIFACT),
                                Filter::Whose(&Players::You),
                            ]),
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]),
                        ]),
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ]),
            ManaSet::one(ManaColor::Colorless),
        ),
        Ability::channel(mana("{4}{U}"))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
