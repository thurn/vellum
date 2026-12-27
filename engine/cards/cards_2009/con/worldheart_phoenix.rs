// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldheart Phoenix {3}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying
//! You may cast this card from your graveyard by paying {W}{U}{B}{R}{G} rather than paying its mana
//! cost. If you do, it enters with two +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldheartPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Paid(CastingKind::FromGraveyard))])
    .casting(&[CastingOption::FromGraveyardAlt {
        cost: mana("{W}{U}{B}{R}{G}"),
        parts: &[],
    }])
    .card();
