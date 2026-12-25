// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadhorde Invasion {1}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, you lose 1 life and amass Zombies 1. (Put a +1/+1 counter on an
//! Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie
//! Army creature token first.)
//! Whenever a Zombie token you control with power 6 or greater attacks, it gains lifelink until end
//! of turn.
// End of the generated card header.
// Provisional (unread b255c458f6ed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
        Filter::Token,
        power_at_least(6),
    ])),
);

pub static CARD: CardDef = Printed::DreadhordeInvasion
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(you(), 1),
            amass(crate::tokens::ZOMBIES, 1),
        ])),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[
        Wording::of(0).says_you_at(&[0]).joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
