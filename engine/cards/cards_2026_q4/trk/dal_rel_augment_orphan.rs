// Generated from the card store by `just card header`: notes go below the end marker.
//! Dal R'El, Augment Orphan {1}{R}{G}
//! Legendary Creature — Human Mutant Rogue, 3/3
//!
//! Landfall — Whenever a land you control enters, add {R} or {G}.
//! {3}, Sacrifice a land: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{ManaGain, OneColorTerms};

const RED_OR_GREEN: Effect = Effect::Mana(ManaGain::OfOneColor {
    player: Players::You,
    amount: Amount::Fixed(1),
    terms: OneColorTerms::PLAIN.among(Colors::RED.union(Colors::GREEN)),
});

pub static CARD: CardDef = Printed::DalRelAugmentOrphan
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&RED_OR_GREEN),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
