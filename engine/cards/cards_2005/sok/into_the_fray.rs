// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Fray {R}
//! Instant — Arcane
//!
//! Target creature attacks this turn if able.
//! Splice onto Arcane {R} (As you cast an Arcane spell, you may reveal this card from your hand and
//! pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (unread 5a945f85596c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::IntoTheFray
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::splice_onto(&ARCANE, mana("{R}")),
    ])
    .card();
