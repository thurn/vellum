// Generated from the card store by `just card header`: notes go below the end marker.
//! Torsten, Founder of Benalia {5}{G}{W}
//! Legendary Creature — Human Soldier, 7/7
//!
//! When Torsten enters, reveal the top seven cards of your library. Put any number of creature
//! and/or land cards from among them into your hand and the rest on the bottom of your library in a
//! random order.
//! When Torsten dies, create seven 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Torsten, Founder of Benalia
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::TorstenFounderOfBenalia
    .abilities(&[
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(7),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        }),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SOLDIER, 7)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SOLDIER]);
