// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutter Grime {4}{G}
//! Enchantment
//!
//! Whenever a nontoken creature you control dies, put a slime counter on this enchantment, then
//! create a green Ooze creature token with "This token's power and toughness are each equal to the
//! number of slime counters on Gutter Grime."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The counters on the Gutter Grime that created the token and on no other.
const SLIME: Amount = Amount::Counters(Objects::Creator, CounterKind::Slime);
static OOZE: CardDef = Token::OozeToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&SLIME, &SLIME)],
    })])
    .card();
const NONTOKEN_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GutterGrime
    .abilities(&[
        Ability::triggered(&NONTOKEN_CREATURE_DIES).effect(&sequence(&[
            add_counters(this(), CounterKind::Slime, 1),
            create_tokens(you(), &OOZE, 1),
        ])),
    ])
    .card()
    .creating(&[&OOZE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
