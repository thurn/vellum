// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Aerialist {1}{U}
//! Creature — Merfolk Scout, 2/1
//!
//! Flying
//! {4}{G/P}: Transform this creature. Activate only as a sorcery. ({G/P} can be paid with either
//! {G} or 2 life.)
//!
//! Skyclave Invader
//! Creature — Phyrexian Merfolk Scout, 2/4
//!
//! Flying
//! When this creature transforms into Skyclave Invader, look at the top card of your library. If
//! it's a land card, you may put it onto the battlefield. If you don't put the card onto the
//! battlefield, put it into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SkyclaveAerialist,
    PrintedShape::SkyclaveAerialist,
    &[
        Printed::SkyclaveAerialist
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::activated(Cost::mana(mana("{G/P}{4}")))
                .as_a_sorcery()
                .effect(&transform(this()))]),
        Printed::SkyclaveInvader
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .effect(&dig_choose(
                you(),
                1,
                &Choose {
                    count: 1,
                    up_to: false,
                    filter: Filter::Any,
                    to: PutTo::BattlefieldOrHand {
                        tapped: false,
                        only: Types::LAND,
                        your_turn: false,
                    },
                    different: None,
                },
                LibraryRest::Top,
            ))])
            .wordings(&[Wording::of(0).refers(&[
                (1, Reference::Name),
                (2, Reference::It),
                (3, Reference::It),
                (4, Reference::The(ReferenceNoun::Card)),
                (5, Reference::It),
            ])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
