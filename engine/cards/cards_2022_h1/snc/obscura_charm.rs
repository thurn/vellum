// Generated from the card store by `just card header`: notes go below the end marker.
//! Obscura Charm {W}{U}{B}
//! Instant
//!
//! Choose one —
//! • Return target multicolored permanent card with mana value 3 or less from your graveyard to the
//! battlefield tapped.
//! • Counter target instant or sorcery spell.
//! • Destroy target creature or planeswalker with mana value 3 or less.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ObscuraCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Multicolored,
                    mana_value_at_most(3),
                    Filter::Owned(&Players::You),
                ]),
            )],
        ),
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                mana_value_at_most(3),
            ]))],
        ),
    ]))])
    .card();
