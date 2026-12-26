// Generated from the card store by `just card header`: notes go below the end marker.
//! Choose Your Weapon {2}{G}
//! Instant
//!
//! Choose one —
//! • Two-Weapon Fighting — Double target creature's power and toughness until end of turn.
//! • Archery — This spell deals 5 damage to target creature with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ChooseYourWeapon
    .abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::MultiplyPt {
                        factor: 2,
                        power: true,
                        toughness: true,
                    }],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            )
            .costed(ManaCost::NONE, Some("Two-Weapon Fighting")),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                },
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]))],
            )
            .costed(ManaCost::NONE, Some("Archery")),
    ]))])
    .card();
