// Generated from the card store by `just card header`: notes go below the end marker.
//! Liege of the Hollows {2}{G}{G}
//! Creature — Spirit, 3/4
//!
//! When this creature dies, each player may pay any amount of mana. Then each player creates a
//! number of 1/1 green Squirrel creature tokens equal to the amount of mana they paid this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Liege of the Hollows
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::LiegeOfTheHollows
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        Effect::Keyword(&pay_mana_in_turns(each_player())),
        for_each_player(
            each_player(),
            &create_tokens_arriving(
                that_player(),
                &SQUIRREL,
                Amount::ManaPaidThisWayBy(Players::ThatPlayer),
                Arrival::NONE,
            ),
        ),
    ]))])
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
