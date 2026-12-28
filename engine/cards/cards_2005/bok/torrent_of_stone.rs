// Generated from the card store by `just card header`: notes go below the end marker.
//! Torrent of Stone {3}{R}
//! Instant — Arcane
//!
//! Torrent of Stone deals 4 damage to target creature.
//! Splice onto Arcane—Sacrifice two Mountains. (As you cast an Arcane spell, you may reveal this
//! card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::TorrentOfStone
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::splice_onto_cost(
            &ARCANE,
            Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Mountain), 2)]),
        ),
    ])
    .card();
