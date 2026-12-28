// Generated from the card store by `just card header`: notes go below the end marker.
//! Killian, Decisive Mentor {1}{W}{B}
//! Legendary Creature — Human Warlock, 2/3
//!
//! Whenever an enchantment you control enters, tap up to one target creature and goad it. (Until
//! your next turn, that creature attacks each combat if able and attacks a player other than you if
//! able.)
//! Whenever one or more creatures that are enchanted by an Aura you control attack, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

const ENCHANTED_ATTACKERS: Trigger = Trigger::attack_with(
    Players::EachPlayer,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnchantedByYou]),
    Declared::ANY,
);

pub static CARD: CardDef = Printed::KillianDecisiveMentor
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[Effect::Tap(target()), goad(target())])),
        Ability::triggered(&ENCHANTED_ATTACKERS).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
