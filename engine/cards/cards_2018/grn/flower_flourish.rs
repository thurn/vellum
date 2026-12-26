// Generated from the card store by `just card header`: notes go below the end marker.
//! Flower {G/W}
//! Sorcery
//!
//! Search your library for a basic Forest or Plains card, reveal it, put it into your hand, then
//! shuffle.
//!
//! Flourish {4}{G}{W}
//! Sorcery
//!
//! Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FlowerFlourish,
    PrintedShape::Flower,
    &[
        Printed::Flower
            .abilities(&[Ability::spell().effect(&search(
                you(),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Subtype(Subtype::Plains),
                    ]),
                ]),
                Found::RevealToHand,
            ))])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]),
        Printed::Flourish.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))]),
    ],
);

