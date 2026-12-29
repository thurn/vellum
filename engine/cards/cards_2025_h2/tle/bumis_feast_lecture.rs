// Generated from the card store by `just card header`: notes go below the end marker.
//! Bumi's Feast Lecture {1}{G}
//! Sorcery — Lesson
//!
//! Create a Food token. Then earthbend X, where X is twice the number of Foods you control. (A Food
//! token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life." To earthbend X,
//! target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1
//! counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::BumisFeastLecture
    .abilities(&[Ability::spell()
        .target(&earthbend_target())
        .effect(&sequence(&[
            create_tokens(you(), &FOOD, 1),
            earthbend(
                target(),
                Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Food),
                        yours(),
                    ]))),
                ),
            ),
        ]))])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
