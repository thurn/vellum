// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Puppetry {1}{U}
//! Instant — Arcane
//!
//! You may tap or untap target permanent.
//! Splice onto Arcane {U} (As you cast an Arcane spell, you may reveal this card from your hand and
//! pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (unread 54d6d9fa8248, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::PsychicPuppetry
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
        Ability::splice_onto(&ARCANE, mana("{U}")),
    ])
    .card();
