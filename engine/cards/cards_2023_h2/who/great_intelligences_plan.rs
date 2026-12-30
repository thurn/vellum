// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Intelligence's Plan {4}{U}{B}
//! Sorcery
//!
//! Draw three cards. Then target opponent faces a villainous choice — They discard three cards, or
//! you may cast a spell from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatIntelligencesPlan
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            draw(you(), 3),
            villainous_choice(
                target_player(),
                &[
                    discard(target_player(), 3),
                    may_cast_free(you(), cards_in(Zone::Hand, &you(), Filter::Any)),
                ],
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
