// Generated from the card store by `just card header`: notes go below the end marker.
//! Geralf, the Fleshwright {2}{U}
//! Legendary Creature — Human Warlock, 2/3
//!
//! Whenever you cast a spell during your turn other than your first spell that turn, create a 2/2
//! blue and black Zombie Rogue creature token.
//! Whenever a Zombie you control enters, put a +1/+1 counter on it for each other Zombie that
//! entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static ZOMBIE_ROGUE: CardDef = Token::ZombieRogueToken.card();

/// "For each other Zombie that entered the battlefield under your control this turn": all of
/// them but the one that entered.
const OTHER_ZOMBIES: Amount = Amount::Difference(
    &Amount::Tally(
        Players::You,
        Tally::EnteredMatching(&Filter::Subtype(Subtype::Zombie)),
        Span::ThisTurn,
    ),
    &Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GeralfTheFleshwright
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::All(&[
                Condition::TurnOf(Players::You),
                Condition::Compare(
                    Amount::SpellsCast(Players::You),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ),
            ]))
            .effect(&create_tokens(you(), &ZOMBIE_ROGUE, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[Filter::Subtype(Subtype::Zombie), yours()])),
        ))
        .effect(&Effect::AddCounters {
            objects: Objects::TriggeredOn,
            kind: CounterKind::PlusOne,
            count: OTHER_ZOMBIES,
        }),
    ])
    .card()
    .creating(&[&ZOMBIE_ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
