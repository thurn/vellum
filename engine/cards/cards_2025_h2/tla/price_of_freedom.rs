// Generated from the card store by `just card header`: notes go below the end marker.
//! Price of Freedom {1}{R}
//! Sorcery — Lesson
//!
//! Destroy target artifact or land an opponent controls. Its controller may search their library
//! for a basic land card, put it onto the battlefield tapped, then shuffle.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::PriceOfFreedom
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::LAND)),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            destroy(target()),
            may(
                its_controller(),
                &search(its_controller(), BASIC_LAND, Found::OntoBattlefieldTapped),
            ),
            draw(you(), 1),
        ]))])
    .card();
