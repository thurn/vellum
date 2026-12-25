// Generated from the card store by `just card header`: notes go below the end marker.
//! Korozda Guildmage {B}{G}
//! Creature — Elf Shaman, 2/2
//!
//! {1}{B}{G}: Target creature gets +1/+1 and gains intimidate until end of turn. (It can't be
//! blocked except by artifact creatures and/or creatures that share a color with it.)
//! {2}{B}{G}, Sacrifice a nontoken creature: Create X 1/1 green Saproling creature tokens, where X
//! is the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (unread 661cb3a05d87, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Korozda Guildmage
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::KorozdaGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}{G}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::INTIMIDATE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{2}{B}{G}"),
            &[CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
            ]))],
        ))
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &SAPROLING,
            Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&SAPROLING]);
