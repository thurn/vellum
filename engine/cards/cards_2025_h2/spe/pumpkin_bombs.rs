// Generated from the card store by `just card header`: notes go below the end marker.
//! Pumpkin Bombs {1}{R}
//! Artifact
//!
//! {T}, Discard two cards: Draw three cards, then put a fuse counter on this artifact. It deals
//! damage equal to the number of fuse counters on it to target opponent. They gain control of this
//! artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::PumpkinBombs
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        ),
    ]))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        draw(you(), 3),
        add_counters(this(), CounterKind::Fuse, 1),
        Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Counters(this(), CounterKind::Fuse),
        },
        modify(
            this(),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        ),
    ]))])
    .card();
