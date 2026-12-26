// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotwidow Pack {2}{B}{G}
//! Creature — Spider, 2/4
//!
//! Reach
//! {3}{B}{G}, Exile a creature card from your graveyard: Create a 1/2 green Spider creature token
//! with reach, then each opponent loses 1 life for each Spider you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rotwidow Pack
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::RotwidowPack
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}{G}"),
        &[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .effect(&sequence(&[
        create_tokens(you(), &SPIDER, 1),
        Effect::LoseLife {
            player: each_opponent(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Spider),
                Filter::Whose(&Players::You),
            ]))),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&SPIDER]);
