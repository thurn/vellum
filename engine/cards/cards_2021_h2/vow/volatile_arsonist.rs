// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Arsonist {3}{R}{R}
//! Creature — Human Werewolf, 4/4
//!
//! Menace, haste
//! Whenever this creature attacks, it deals 1 damage to each of up to one target creature, up to
//! one target player, and/or up to one target planeswalker.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Dire-Strain Anarchist
//! Creature — Werewolf, 5/5
//!
//! Menace, haste
//! Whenever this creature attacks, it deals 2 damage to each of up to one target creature, up to
//! one target player, and/or up to one target planeswalker.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static ONE_EACH: [(Recipients, Amount); 3] = [
    (Recipients::Permanents(target()), Amount::Fixed(1)),
    (
        Recipients::Players(Players::Target(SpecIx::new(1))),
        Amount::Fixed(1),
    ),
    (Recipients::Permanents(nth_target(2)), Amount::Fixed(1)),
];
static TWO_EACH: [(Recipients, Amount); 3] = [
    (Recipients::Permanents(target()), Amount::Fixed(2)),
    (
        Recipients::Players(Players::Target(SpecIx::new(1))),
        Amount::Fixed(2),
    ),
    (Recipients::Permanents(nth_target(2)), Amount::Fixed(2)),
];

const TARGETS: [TargetSpec; 3] = [
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
    TargetSpec::up_to_one(TargetKind::Player, Filter::Any),
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::PLANESWALKER)),
];

pub static CARD: CardDef = card_with_shape(
    Card::VolatileArsonist,
    PrintedShape::VolatileArsonist,
    &[
        Printed::VolatileArsonist
            .keywords(Keywords::MENACE.union(Keywords::HASTE))
            .abilities(&[
                Ability::triggered(&Trigger::ATTACKS)
                    .targeting(&TARGETS)
                    .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                        from: this(),
                        parts: &ONE_EACH,
                    })),
                Ability::daybound(),
            ]),
        Printed::DireStrainAnarchist
            .keywords(Keywords::MENACE.union(Keywords::HASTE))
            .abilities(&[
                Ability::triggered(&Trigger::ATTACKS)
                    .targeting(&TARGETS)
                    .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                        from: this(),
                        parts: &TWO_EACH,
                    })),
                Ability::nightbound(),
            ]),
    ],
);
