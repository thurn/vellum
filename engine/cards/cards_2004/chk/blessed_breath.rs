// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Breath {W}
//! Instant — Arcane
//!
//! Target creature you control gains protection from the color of your choice until end of turn.
//! Splice onto Arcane {W} (As you cast an Arcane spell, you may reveal this card from your hand and
//! pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (unread 30a990ee0fe5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::BlessedBreath
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            )),
        Ability::splice_onto(&ARCANE, mana("{W}")),
    ])
    .card();
