// Generated from the card store by `just card header`: notes go below the end marker.
//! Survival Cache {2}{W}
//! Sorcery
//!
//! You gain 2 life. Then if you have more life than an opponent, draw a card.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurvivalCache
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            gain_life(you(), 2),
            if_then(
                Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::MoreThan,
                    Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
                ),
                &draw(you(), 1),
            ),
        ])),
        Ability::rebound(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
