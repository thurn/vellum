// Generated from the card store by `just card header`: notes go below the end marker.
//! Archdruid's Charm {G}{G}{G}
//! Instant
//!
//! Choose one —
//! • Search your library for a creature or land card and reveal it. Put it onto the battlefield
//! tapped if it's a land card. Otherwise, put it into your hand. Then shuffle.
//! • Put a +1/+1 counter on target creature you control. It deals damage equal to its power to
//! target creature you don't control.
//! • Exile target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature or land card", which goes onto the battlefield tapped if it is a land card.
const CREATURE_OR_LAND: Found = Found::ByType(ByType {
    types: Types::LAND,
    matching: PutTo::Battlefield { tapped: true },
    otherwise: PutTo::Hand { reveal: false },
});

pub static CARD: CardDef = Printed::ArchdruidsCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &search(
                you(),
                Filter::AnyOf(&[creature(), land()]),
                CREATURE_OR_LAND,
            ),
            &[],
        ),
        Mode::new(
            &sequence(&[
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Fixed(1),
                },
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(nth_target(1)),
                    amount: Amount::Power(target()),
                }),
            ]),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
            ],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::ENCHANTMENT),
            ))],
        ),
    ]))])
    .card();
