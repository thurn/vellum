// Generated from the card store by `just card header`: notes go below the end marker.
//! Parcelbeast {2}{G}{U}
//! Creature — Elemental Beast, 2/4
//!
//! Mutate {G}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! {1}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the
//! battlefield. If you don't put the card onto the battlefield, put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Parcelbeast
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&dig_choose(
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
        )),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (2, Reference::The(ReferenceNoun::Card)),
        (3, Reference::It),
    ])])
    .casting(&[CastingOption::mutate(mana("{G}{U}"), 1)])
    .card();
