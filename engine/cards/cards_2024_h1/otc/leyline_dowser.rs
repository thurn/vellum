// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Dowser {2}
//! Artifact
//!
//! {1}, {T}: Mill a card. You may put an instant or sorcery card milled this way into your hand.
//! Tap an untapped legendary creature you control: Untap this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::LeylineDowser
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            mill(you(), 1),
            may_choose(
                you(),
                Objects::Matching(
                    &those(),
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&Effect::Untap(this())),
    ])
    .card();
