// Generated from the card store by `just card header`: notes go below the end marker.
//! Sibylline Soothsayer {2}{R}
//! Creature — Human Warlock, 3/2
//!
//! Temporal Foresight — When this creature enters, reveal cards from the top of your library until
//! you reveal a nonland card with mana value 3 or greater. Exile that card with three time counters
//! on it. If it doesn't have suspend, it gains suspend. Put the rest of the revealed cards on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SibyllineSoothsayer
    .abilities(&[when_enters(&sequence(&[
        Effect::RevealUntil {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                mana_value_at_least(3),
            ]),
            then: Some(&Revealed::new(
                PutTo::Exile,
                LibraryRest::Bottom(LibraryOrder::Random),
            )),
        },
        add_counters(Objects::LastOfThose, CounterKind::Time, 3),
        Effect::Keyword(&KeywordEffect::GainSuspend(those())),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Temporal Foresight")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
