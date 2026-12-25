// Generated from the card store by `just card header`: notes go below the end marker.
//! Test of Courage {G}
//! Instant
//!
//! Choose one —
//! • Alter the Past — Exile target card from a graveyard. You gain 2 life.
//! • Obliterate the Transwarp Network — Destroy target artifact or enchantment with mana value 3 or
//! less.
// End of the generated card header.
// Provisional (unread 74bf6d6e9ebb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestOfCourage
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[exile(target()), gain_life(you(), 2)]),
            &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
        )
        .costed(ManaCost::NONE, Some("Alter the Past")),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(3)]),
                    Filter::All(&[Filter::Types(Types::ENCHANTMENT), mana_value_at_most(3)]),
                ]),
            )],
        )
        .costed(ManaCost::NONE, Some("Obliterate the Transwarp Network")),
    ]))])
    .card();
