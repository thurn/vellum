// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul-Tongue Invocation {2}{B}
//! Instant
//!
//! As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
//! Target player sacrifices a creature of their choice. If you revealed a Dragon card or controlled
//! a Dragon as you cast this spell, you gain 4 life.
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

pub static CARD: CardDef = Printed::FoulTongueInvocation
    .casting(&[REVEAL])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            if_then(BONUS, &gain_life(you(), 4)),
        ]))])
    .card();
