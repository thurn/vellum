// Generated from the card store by `just card header`: notes go below the end marker.
//! Snarl Song {5}{G}
//! Sorcery
//!
//! Converge — Create two 0/0 green and blue Fractal creature tokens. Put X +1/+1 counters on each
//! of them and you gain X life, where X is the number of colors of mana spent to cast this spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Snarl Song
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::SnarlSong
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        create_tokens(you(), &FRACTAL, 2),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::Paid(PaidAmount::ColorsSpent),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::Paid(PaidAmount::ColorsSpent),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card()
    .creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
