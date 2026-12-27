// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindbreak Trap {2}{U}{U}
//! Instant — Trap
//!
//! If an opponent cast three or more spells this turn, you may pay {0} rather than pay this spell's
//! mana cost.
//! Exile any number of target spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindbreakTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(u8::MAX, TargetKind::Spell, Filter::Any))
        .effect(&exile(target()))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ),
        mana("{0}"),
        &[],
    )])
    .card();
