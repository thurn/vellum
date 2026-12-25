// Generated from the card store by `just card header`: notes go below the end marker.
//! Port of Karfell
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {3}{U}{B}{B}, {T}, Sacrifice this land: Mill four cards, then return a creature card from your
//! graveyard to the battlefield tapped. (To mill a card, put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread a0413a9e1fb7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PortOfKarfell
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(
            mana("{3}{U}{B}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&sequence(&[
            mill(you(), 4),
            sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ]),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
