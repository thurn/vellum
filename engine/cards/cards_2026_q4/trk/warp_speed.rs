// Generated from the card store by `just card header`: notes go below the end marker.
//! Warp Speed {2}{G}
//! Enchantment
//!
//! Lands you control enter untapped.
//! When this enchantment enters, search your library for a basic land card or Planet card, reveal
//! it, put it into your hand, then shuffle.
//! Strange new worlds — {7}{U}{U}, Sacrifice this enchantment: Draw two cards. This ability costs
//! {X} less to activate, where X is the number of differently named lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarpSpeed
    .abilities(&[
        Ability::replacing(&Replacement::enter_untapped(&Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&search(
            you(),
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Filter::Subtype(Subtype::Planet),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(mana("{7}{U}{U}"), &[CostPart::SACRIFICE]))
            .costs_less_by(&Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ))
            .where_x()
            .effect(&draw(you(), 2)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(2, "Strange new worlds")])
    .card();
