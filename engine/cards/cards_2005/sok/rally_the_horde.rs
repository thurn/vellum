// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Horde {5}{R}
//! Sorcery
//!
//! Exile the top card of your library. Exile the top card of your library. Exile the top card of
//! your library. If the last card exiled isn't a land card, repeat this process. Create a 1/1 red
//! Warrior creature token for each nonland card exiled this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static WARRIOR: CardDef = Token::WarriorToken.card();
const EXILE_ONE: Effect = exile(top_of_library(&Players::You, 1));
static EXILE_THREE: Effect = sequence(&[EXILE_ONE, EXILE_ONE, EXILE_ONE]);

pub static CARD: CardDef = Printed::RallyTheHorde
    .abilities(&[Ability::spell().effect(&sequence(&[
        repeat_while(
            you(),
            &EXILE_THREE,
            &Condition::Is(Objects::Those, nonland()),
        ),
        create_tokens_arriving(
            you(),
            &WARRIOR,
            Amount::Count(&Objects::Matching(&Objects::ExiledThisWay, nonland())),
            Arrival::NONE,
        ),
    ]))])
    .card()
    .creating(&[&WARRIOR]);
