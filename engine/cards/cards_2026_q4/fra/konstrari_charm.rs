// Generated from the card store by `just card header`: notes go below the end marker.
//! Konstrari Charm {R}{G}
//! Instant
//!
//! Choose one —
//! • Konstrari Charm deals 6 damage to target creature with flying.
//! • Put two +1/+1 counters on target creature. It gains trample until end of turn.
//! • Add {C}{C}{C}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KonstrariCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Keywords(Keywords::FLYING),
            ]))],
        ),
        Mode::new(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 2),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &add_mana_of_kind(you(), ManaColor::Colorless, Amount::Fixed(3)),
            &[],
        ),
    ]))])
    .card();
