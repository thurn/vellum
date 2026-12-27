// Generated from the card store by `just card header`: notes go below the end marker.
//! Scaleguard Sentinels {G}{G}
//! Creature — Human Soldier, 2/3
//!
//! As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
//! This creature enters with a +1/+1 counter on it if you revealed a Dragon card or controlled a
//! Dragon as you cast this spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The caster may reveal one Dragon card from hand as an additional cost.
const REVEAL: CastingOption = CastingOption::Additional {
    cost: ManaCost::NONE,
    parts: &[CostPart::choose(&Objects::All {
        zone: Zone::Hand,
        filter: Filter::All(&[
            Filter::Subtype(Subtype::Dragon),
            Filter::Whose(&Players::You),
        ]),
    })],
};

/// The caster revealed a Dragon card, or controlled a Dragon as the spell became cast.
const BONUS: Condition = Condition::Any(&[
    Condition::Paid(CastingKind::Additional),
    Condition::AsCast(&exists(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        yours(),
    ])))),
]);

pub static CARD: CardDef = Printed::ScaleguardSentinels
    .casting(&[REVEAL])
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&BONUS)])
    .card();
