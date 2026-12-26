// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone, Quandrix Prodigy {G}{U}
//! Legendary Creature — Human Wizard, 1/2
//!
//! {1}, {T}: You may put a land card from your hand onto the battlefield tapped.
//! {4}, {T}: Draw a card. If you control eight or more lands, draw two cards instead.
// End of the generated card header.
// Provisional (unread a2d0a44622cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ZimoneQuandrixProdigy
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(those())
            }),
        ])),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ),
            &draw(you(), 2),
            &draw(you(), 1),
        )),
    ])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card();
