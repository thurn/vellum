// Generated from the card store by `just card header`: notes go below the end marker.
//! Hostile Takeover {2}{U}{B}{R}
//! Sorcery
//!
//! Up to one target creature has base power and toughness 1/1 until end of turn. Up to one other
//! target creature has base power and toughness 4/4 until end of turn. Then Hostile Takeover deals
//! 3 damage to each creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HostileTakeover
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, creature()),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()).distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(1),
                    &Amount::Fixed(1),
                )],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::SetBasePt(
                    &Amount::Fixed(4),
                    &Amount::Fixed(4),
                )],
                Duration::EndOfTurn,
            ),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(creature())),
                amount: Amount::Fixed(3),
            },
        ]))])
    .card();
