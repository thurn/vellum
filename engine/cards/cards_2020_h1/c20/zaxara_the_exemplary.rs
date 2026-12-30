// Generated from the card store by `just card header`: notes go below the end marker.
//! Zaxara, the Exemplary {1}{B}{G}{U}
//! Legendary Creature — Nightmare Hydra, 2/3
//!
//! Deathtouch
//! {T}: Add two mana of any one color.
//! Whenever you cast a spell with {X} in its mana cost, create a 0/0 green Hydra creature token,
//! then put X +1/+1 counters on it.
// End of the generated card header.

use crate::prelude::*;

// Token printings as made by: Zaxara, the Exemplary
static HYDRA: CardDef = Token::HydraToken.card();

pub static CARD: CardDef = Printed::ZaxaraTheExemplary
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(2)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::ManaCostHasX)).effect(&sequence(&[
            create_tokens(you(), &HYDRA, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::TriggeringX,
            },
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&HYDRA]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
