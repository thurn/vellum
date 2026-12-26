// Generated from the card store by `just card header`: notes go below the end marker.
//! Regent's Authority {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it's an enchantment creature or legendary
//! creature, instead put a +1/+1 counter on it and it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTMENT_OR_LEGENDARY: Filter = Filter::AnyOf(&[
    Filter::All(&[Filter::Types(Types::ENCHANTMENT), creature()]),
    Filter::All(&[Filter::Supertypes(Supertypes::LEGENDARY), creature()]),
]);

pub static CARD: CardDef = Printed::RegentsAuthority
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), ENCHANTMENT_OR_LEGENDARY),
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
            ]),
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
