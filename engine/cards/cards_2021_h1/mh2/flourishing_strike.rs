// Generated from the card store by `just card header`: notes go below the end marker.
//! Flourishing Strike {1}{G}
//! Instant
//!
//! Choose one —
//! • Flourishing Strike deals 5 damage to target creature with flying.
//! • Target creature gets +3/+3 until end of turn.
//! Entwine {2}{G} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlourishingStrike
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .card();
