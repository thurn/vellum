// Generated from the card store by `just card header`: notes go below the end marker.
//! Elektra, Femme Fatale {3}{R}
//! Legendary Creature — Human Assassin Hero, 3/2
//!
//! When Elektra enters, you may have her deal 2 damage to you. When you do, she deals 4 damage to
//! target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElektraFemmeFatale
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &deal_damage_to(you(), 2)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
