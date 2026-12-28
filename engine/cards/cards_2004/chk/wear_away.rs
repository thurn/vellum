// Generated from the card store by `just card header`: notes go below the end marker.
//! Wear Away {G}{G}
//! Instant — Arcane
//!
//! Destroy target artifact or enchantment.
//! Splice onto Arcane {3}{G} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::WearAway
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::splice_onto(&ARCANE, mana("{3}{G}")),
    ])
    .card();
