// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilhelt, the Rotcleaver {2}{U}{B}
//! Legendary Creature — Zombie Warrior, 3/3
//!
//! Whenever another Zombie you control dies, if it didn't have decayed, create a 2/2 black Zombie
//! creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
//! At the beginning of your end step, you may sacrifice a Zombie. If you do, draw a card.
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WilheltTheRotcleaver
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .only_if(&Condition::Not(&Condition::Is(
                Objects::TriggeredOn,
                Filter::Keywords(Keywords::DECAYED),
            )))
            .effect(&create_tokens(you(), &ZOMBIE_DECAYED, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Zombie), 1),
            ),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
