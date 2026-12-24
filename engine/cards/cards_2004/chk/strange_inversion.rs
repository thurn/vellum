// Generated from the card store by `just card header`: notes go below the end marker.
//! Strange Inversion {2}{R}
//! Instant — Arcane
//!
//! Switch target creature's power and toughness until end of turn.
//! Splice onto Arcane {1}{R} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (unread 490bd840491b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::StrangeInversion
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::SwitchPt],
                Duration::EndOfTurn,
            )),
        Ability::splice_onto(&ARCANE, mana("{1}{R}")),
    ])
    .card();
