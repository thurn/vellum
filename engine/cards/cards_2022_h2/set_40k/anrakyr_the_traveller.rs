// Generated from the card store by `just card header`: notes go below the end marker.
//! Anrakyr the Traveller {4}{B}
//! Legendary Artifact Creature — Necron, 4/4
//!
//! Lord of the Pyrrhian Legions — Whenever Anrakyr the Traveller attacks, you may cast an artifact
//! spell from your hand or graveyard by paying life equal to its mana value rather than paying its
//! mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: CastTerms = CastTerms::PLAIN
    .spells(&Filter::Types(Types::ARTIFACT))
    .pay_life_mana_value();

pub static CARD: CardDef = Printed::AnrakyrTheTraveller
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&may_cast_on(
        you(),
        Objects::And(
            &cards_in(Zone::Hand, &Players::You, Filter::Any),
            &cards_in(Zone::Graveyard, &Players::You, Filter::Any),
        ),
        &TERMS,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Lord of the Pyrrhian Legions")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
