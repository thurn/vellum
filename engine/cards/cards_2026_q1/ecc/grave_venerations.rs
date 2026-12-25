// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Venerations {3}{B}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your end step, if you're the monarch, return up to one target creature card
//! from your graveyard to your hand.
//! Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread f6ff20762f81, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GraveVenerations
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&TRIGGER_0)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
