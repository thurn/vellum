// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconic Roar {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
//! Draconic Roar deals 3 damage to target creature. If you revealed a Dragon card or controlled a
//! Dragon as you cast this spell, Draconic Roar deals 3 damage to that creature's controller.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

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

pub static CARD: CardDef = Printed::DraconicRoar
    .casting(&[REVEAL])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            if_then(BONUS, &deal_damage_to(controller_of(target()), 3)),
        ]))])
    .card();
