// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust Animus {1}{W}
//! Creature — Spirit, 2/3
//!
//! Flying
//! If you control five or more untapped lands, this creature enters with two +1/+1 counters and a
//! lifelink counter on it.
//! Plot {1}{W} (You may pay {1}{W} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you control five or more untapped lands".
static FIVE_UNTAPPED_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        land(),
        yours(),
        Filter::Not(&Filter::Tapped),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::DustAnimus
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&FIVE_UNTAPPED_LANDS),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Lifelink,
            &Amount::Fixed(1),
        ))
        .only_if(&FIVE_UNTAPPED_LANDS)
        .in_paragraph_before(),
        Ability::plot(mana("{1}{W}")),
    ])
    .card();
