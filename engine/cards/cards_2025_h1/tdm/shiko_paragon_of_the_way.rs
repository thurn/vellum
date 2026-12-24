// Generated from the card store by `just card header`: notes go below the end marker.
//! Shiko, Paragon of the Way {2}{U}{R}{W}
//! Legendary Creature — Spirit Dragon, 4/5
//!
//! Flying, vigilance
//! When Shiko enters, exile target nonland card with mana value 3 or less from your graveyard. Copy
//! it, then you may cast the copy without paying its mana cost. (A copy of a permanent spell
//! becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPELL_CARD: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    nonland(),
    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
    yours(),
]));

pub static CARD: CardDef = Printed::ShikoParagonOfTheWay
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&sequence(&[
        exile(target()),
        may_cast_copy_free(Players::You, those()),
    ]))
    .target(&SPELL_CARD)])
    .card();
