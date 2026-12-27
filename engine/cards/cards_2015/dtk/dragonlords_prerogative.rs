// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlord's Prerogative {4}{U}{U}
//! Instant
//!
//! As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
//! If you revealed a Dragon card or controlled a Dragon as you cast this spell, this spell can't be
//! countered.
//! Draw four cards.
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

static CANT_BE_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Counter(Objects::This),
    when: When::Never,
};

pub static CARD: CardDef = Printed::DragonlordsPrerogative
    .casting(&[REVEAL])
    .abilities(&[
        Ability::rule_change(&CANT_BE_COUNTERED).only_if(&BONUS),
        Ability::spell().effect(&draw(you(), 4)),
    ])
    .card();
