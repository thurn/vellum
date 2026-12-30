// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyrdom {1}{W}{W}
//! Instant
//!
//! Until end of turn, target creature you control gains "{0}: The next 1 damage that would be dealt
//! to target creature, planeswalker, or player this turn is dealt to this creature instead." Only
//! you may activate this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Martyrdom
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::activated(Cost::mana(mana("{0}")))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&redirect_next_from_any_target_to_this(
            RedirectedAmount::Fixed(1),
        ))
        .only_granter()])
    .card();
