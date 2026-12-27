// Generated from the card store by `just card header`: notes go below the end marker.
//! Timely Reinforcements {2}{W}
//! Sorcery
//!
//! If you have less life than an opponent, you gain 6 life. If you control fewer creatures than an
//! opponent, create three 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Timely Reinforcements
static SOLDIER: CardDef = Token::SoldierToken.card();

const fn an_opponent_has_more(amount: &'static Amount) -> Condition {
    Condition::Compare(
        Amount::Most(each_opponent(), amount),
        Comparison::MoreThan,
        *amount,
    )
}

pub static CARD: CardDef = Printed::TimelyReinforcements
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            an_opponent_has_more(&Amount::Life(you())),
            &gain_life(you(), 6),
        ),
        if_then(
            an_opponent_has_more(&Amount::Count(&permanents(Filter::All(&[
                creature(),
                yours(),
            ])))),
            &create_tokens(you(), &SOLDIER, 3),
        ),
    ]))])
    .card()
    .creating(&[&SOLDIER]);
