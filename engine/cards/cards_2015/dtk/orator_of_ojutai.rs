// Generated from the card store by `just card header`: notes go below the end marker.
//! Orator of Ojutai {1}{W}
//! Creature — Bird Monk, 0/4
//!
//! As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
//! Defender, flying
//! When this creature enters, if you revealed a Dragon card or controlled a Dragon as you cast this
//! spell, draw a card.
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

pub static CARD: CardDef = Printed::OratorOfOjutai
    .casting(&[REVEAL])
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&BONUS)
        .effect(&draw(you(), 1))])
    .card();
