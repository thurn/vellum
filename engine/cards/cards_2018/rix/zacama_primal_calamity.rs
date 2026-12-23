// Generated from the card store by `just card header`: notes go below the end marker.
//! Zacama, Primal Calamity {6}{R}{G}{W}
//! Legendary Creature — Elder Dinosaur, 9/9
//!
//! Reach, vigilance, trample
//! When Zacama enters, if you cast it, untap all lands you control.
//! {2}{R}: Zacama deals 3 damage to target creature.
//! {2}{G}: Destroy target artifact or enchantment.
//! {2}{W}: You gain 3 life.
// End of the generated card header.
// Phase draft 45294f08f6e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZacamaPrimalCalamity
    .keywords(
        Keywords::REACH
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Cast(Objects::This))
            .effect(&Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&gain_life(you(), 3)),
    ])
    .card();
