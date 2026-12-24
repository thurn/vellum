// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Hex {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever a player cycles a card, put a plague counter on this Aura.
//! Enchanted creature gets -1/-1 for each plague counter on this Aura.
// End of the generated card header.
// Provisional (unread f46521027307, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitheringHex
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&add_counters(this(), CounterKind::Plague, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Plague),
                &Amount::Counters(Objects::This, CounterKind::Plague),
                PtSigns::Minus,
            )],
        }),
    ])
    .card();
