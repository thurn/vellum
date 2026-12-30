// Generated from the card store by `just card header`: notes go below the end marker.
//! Guile, Sonic Soldier {1}{U}{R}{W}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Whenever Guile, Sonic Soldier enters or attacks, put a charge counter on him or remove one from
//! him. When you remove a counter this way, choose one —
//! • Sonic Boom — Guile, Sonic Soldier deals 4 damage to any target.
//! • Flash Kick — Guile, Sonic Soldier gains lifelink and indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const CHARGE_OR_SPEND: Effect = if_else(
    Condition::Compare(
        Amount::Counters(Objects::This, CounterKind::Charge),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    &one_of(&[
        add_counters(this(), CounterKind::Charge, 1),
        sequence(&[
            remove_counters(this(), CounterKind::Charge, 1),
            reflexive(Condition::Did, 2),
        ]),
    ]),
    &add_counters(this(), CounterKind::Charge, 1),
);

pub static CARD: CardDef = Printed::GuileSonicSoldier
    .abilities(&[
        when_enters(&CHARGE_OR_SPEND),
        whenever_attacks(&CHARGE_OR_SPEND).in_paragraph_before(),
        Ability::triggered(&Trigger::REFLEXIVE).choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Fixed(4),
                },
                &[TargetSpec::any_target()],
            )
            .costed(ManaCost::NONE, Some("Sonic Boom")),
            Mode::new(
                &modify(
                    this(),
                    &[Modification::AddKeywords(
                        Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
                    )],
                    Duration::EndOfTurn,
                ),
                &[],
            )
            .costed(ManaCost::NONE, Some("Flash Kick")),
        ])),
    ])
    .card();
