// Generated from the card store by `just card header`: notes go below the end marker.
//! Atla Palani, Nest Tender {1}{R}{G}{W}
//! Legendary Creature — Human Shaman, 2/3
//!
//! {2}, {T}: Create a 0/1 green Egg creature token with defender.
//! Whenever an Egg you control dies, reveal cards from the top of your library until you reveal a
//! creature card. Put that card onto the battlefield and the rest on the bottom of your library in
//! a random order.
// End of the generated card header.
// Provisional (unread 7133e9e6ceb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Atla Palani, Nest Tender
static EGG: CardDef = Token::EggToken.keywords(Keywords::DEFENDER).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Egg),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AtlaPalaniNestTender
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &EGG,
            1,
        )),
        Ability::triggered(&TRIGGER_1).effect(&reveal_until_then(
            you(),
            Filter::Types(Types::CREATURE),
            &Revealed {
                found: PutTo::Battlefield { tapped: false },
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        )),
    ])
    .card()
    .creating(&[&EGG]);
