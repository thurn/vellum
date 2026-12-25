// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of the Iron Throne {2}{B}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever an artifact or creature you control is put into a
//! graveyard from the battlefield, each opponent loses 1 life."
// End of the generated card header.
// Provisional (unread fb2863ffdc97, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::AgentOfTheIronThrone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1))])
    .card();
