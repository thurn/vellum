// Generated from the card store by `just card header`: notes go below the end marker.
//! Oversimplify {3}{G}{U}
//! Sorcery
//!
//! Exile all creatures. Each player creates a 0/0 green and blue Fractal creature token and puts a
//! number of +1/+1 counters on it equal to the total power of creatures they controlled that were
//! exiled this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CounteredTokens;

// Token printings as made by: Oversimplify
static FRACTAL: CardDef = Token::FractalToken.card();

/// "Creatures they controlled", of the player who creates the Fractal.
const THEIR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::ThatPlayer),
]);

pub static CARD: CardDef = Printed::Oversimplify
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::Types(Types::CREATURE))),
        for_each_player(
            each_player(),
            &Effect::CreateTokensWithCounters(&CounteredTokens {
                player: that_player(),
                token: &FRACTAL,
                count: Amount::Fixed(1),
                kind: CounterKind::PlusOne,
                counters: Amount::PowerExiledMatching(&THEIR_CREATURES),
            }),
        ),
    ]))])
    .card()
    .creating(&[&FRACTAL]);
