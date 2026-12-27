// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Pack {5}{G}
//! Enchantment
//!
//! At the beginning of your end step, you may sacrifice a nontoken creature. If you do, create X
//! 2/2 green Wolf creature tokens, where X is the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Feed the Pack
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::FeedThePack
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(
                        you(),
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                        1,
                    ),
                ),
                if_then(
                    Condition::Did,
                    &create_tokens_arriving(
                        you(),
                        &WOLF,
                        Amount::Toughness(Objects::Sacrificed),
                        Arrival::NONE,
                    ),
                ),
            ])),
    ])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
