// Generated from the card store by `just card header`: notes go below the end marker.
//! Mjölnir, Storm Hammer {4}
//! Legendary Artifact — Equipment
//!
//! When Mjölnir enters, attach it to target legendary creature you control.
//! Whenever equipped creature attacks, tap target creature defending player controls and put a stun
//! counter on it. Then Mjölnir deals damage to each opponent equal to the number of tapped
//! creatures that opponent controls.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPPED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::AttachedTo,
);

/// "Damage to each opponent equal to the number of tapped creatures that opponent controls".
static BY_TAPPED_CREATURES: [(Recipients, Amount); 1] = [(
    Recipients::Players(each_opponent()),
    Amount::Count(&permanents_controlled_by(
        &Players::ThatPlayer,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
    )),
)];

pub static CARD: CardDef = Printed::MjolnirStormHammer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])))
            .effect(&attach(this(), target())),
        Ability::triggered(&EQUIPPED_ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
                Effect::Damage(DamageInstruction::DealDamageSplit {
                    from: this(),
                    parts: &BY_TAPPED_CREATURES,
                }),
            ])),
        Ability::equip(mana("{4}")),
    ])
    .card();
