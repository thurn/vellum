// Generated from the card store by `just card header`: notes go below the end marker.
//! Verix Bladewing {2}{R}{R}
//! Legendary Creature — Dragon, 4/4
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! Flying
//! When Verix Bladewing enters, if it was kicked, create Karox Bladewing, a legendary 4/4 red
//! Dragon creature token with flying.
// End of the generated card header.
// Provisional (unread daf075c8fc16, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Verix Bladewing
static KAROX_BLADEWING: CardDef = Token::KaroxBladewing.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::VerixBladewing
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&create_tokens(you(), &KAROX_BLADEWING, 1))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&KAROX_BLADEWING]);
