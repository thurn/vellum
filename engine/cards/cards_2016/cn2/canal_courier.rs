// Generated from the card store by `just card header`: notes go below the end marker.
//! Canal Courier {5}{U}
//! Creature — Human Rogue, 3/5
//!
//! When this creature enters, you become the monarch.
//! Whenever this creature and another creature attack different players, this creature can't be
//! blocked this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACK_DIFFERENT_PLAYERS: Trigger = Trigger::attacks_with_other(
    vellum_card::Subject::This,
    &Filter::AttackingAnotherPlayerThan(&Objects::This),
    Players::You,
);

pub static CARD: CardDef = Printed::CanalCourier
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&ATTACK_DIFFERENT_PLAYERS).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfCombat,
        )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
