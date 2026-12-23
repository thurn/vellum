// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpharael, Dreaming Acolyte {1}{U}{B}
//! Legendary Creature — Human Cleric, 2/3
//!
//! When Alpharael enters, draw two cards. Then discard two cards unless you discard an artifact
//! card.
//! During your turn, Alpharael has deathtouch.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpharaelDreamingAcolyte
    .abilities(&[
        when_enters(&sequence(&[
            draw(you(), 2),
            unless(
                &discard(you(), 2),
                you(),
                Cost::part(&CostPart::discard(Filter::Types(Types::ARTIFACT))),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
