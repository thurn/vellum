// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolrael, Mwonvuli Recluse {1}{G}
//! Legendary Creature — Human Druid, 1/2
//!
//! Whenever you draw your second card each turn, create a 2/2 green Cat creature token.
//! {4}{G}{G}: Until end of turn, creatures you control have base power and toughness X/X, where X
//! is the number of cards in your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jolrael, Mwonvuli Recluse
static CAT: CardDef = Token::CatTokenG22.card();

pub static CARD: CardDef =
    Printed::JolraelMwonvuliRecluse
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &CAT, 1)),
            Ability::activated(Cost::mana(mana("{4}{G}{G}")))
                .where_x()
                .effect(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::SetBasePt(
                        &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                        &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                    )],
                    Duration::EndOfTurn,
                )),
        ])
        .card()
        .creating(&[&CAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
