// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar's Scorn {U}{U}
//! Instant
//!
//! As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
//! Counter target spell unless its controller pays {1}. If you revealed a Dragon card or controlled
//! a Dragon as you cast this spell, counter that spell instead.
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

pub static CARD: CardDef = Printed::SilumgarsScorn
    .casting(&[REVEAL])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            BONUS,
            &counter(target()),
            &unless_its_controller_pays(&counter(target()), mana("{1}")),
        ))])
    .card();
