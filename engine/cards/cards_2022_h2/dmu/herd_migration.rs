// Generated from the card store by `just card header`: notes go below the end marker.
//! Herd Migration {6}{G}
//! Sorcery
//!
//! Domain — Create a 3/3 green Beast creature token for each basic land type among lands you
//! control.
//! {1}{G}, Discard this card: Search your library for a basic land card, reveal it, put it into
//! your hand, then shuffle. You gain 3 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Herd Migration
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::HerdMigration
    .abilities(&[
        Ability::spell().effect(&create_tokens_arriving(
            you(),
            &BEAST,
            Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&sequence(&[
                search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::RevealToHand,
                ),
                gain_life(you(), 3),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card()
    .creating(&[&BEAST]);
