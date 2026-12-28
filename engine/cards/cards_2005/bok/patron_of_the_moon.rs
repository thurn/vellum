// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Moon {5}{U}{U}
//! Legendary Creature — Spirit, 5/4
//!
//! Moonfolk offering (You may cast this spell any time you could cast an instant by sacrificing a
//! Moonfolk and paying the difference in mana costs between this and the sacrificed Moonfolk. Mana
//! cost includes color.)
//! Flying
//! {1}: Put up to two land cards from your hand onto the battlefield tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PatronOfTheMoon
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Subtype(Subtype::Moonfolk),
    )])])
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(2)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(those())
            }),
        ])),
    ])
    .card();
