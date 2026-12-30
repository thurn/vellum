// Generated from the card store by `just card header`: notes go below the end marker.
//! Archivist of Gondor {2}{U}
//! Creature — Human Advisor, 2/3
//!
//! When your commander deals combat damage to a player, if there is no monarch, you become the
//! monarch.
//! At the beginning of the monarch's end step, that player draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER_HITS: Trigger = Trigger::deals_damage(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Owned(&Players::You),
        Filter::Commander,
    ])),
    vellum_card::Dealing::Combat,
    vellum_card::DealtTo::Player,
)
.whose(Players::EachPlayer);

pub static CARD: CardDef = Printed::ArchivistOfGondor
    .abilities(&[
        Ability::triggered(&COMMANDER_HITS)
            .only_if(&Condition::NoMonarch)
            .effect(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::Monarch))
            .effect(&draw(Players::ThatPlayer, 1)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
