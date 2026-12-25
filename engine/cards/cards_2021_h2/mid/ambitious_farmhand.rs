// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambitious Farmhand {1}{W}
//! Creature — Human Peasant, 1/1
//!
//! When this creature enters, you may search your library for a basic Plains card, reveal it, put
//! it into your hand, then shuffle.
//! Coven — {1}{W}{W}: Transform this creature. Activate only if you control three or more creatures
//! with different powers.
//!
//! Seasoned Cathar
//! Creature — Human Knight, 3/3
//!
//! Lifelink
// End of the generated card header.
// Provisional (unread bf7c686f222b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AmbitiousFarmhand,
    PrintedShape::AmbitiousFarmhand,
    &[
        Printed::AmbitiousFarmhand.abilities(&[
            when_enters(&may(
                you(),
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::RevealToHand,
                ),
            )),
            Ability::activated(Cost::mana(mana("{1}{W}{W}")))
                .only_if(&Condition::Compare(
                    Amount::Distinct(
                        Quality::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ))
                .coven()
                .effect(&transform(this())),
        ]),
        Printed::SeasonedCathar.keywords(Keywords::LIFELINK),
    ],
);
