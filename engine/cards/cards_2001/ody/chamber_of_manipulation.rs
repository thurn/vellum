// Generated from the card store by `just card header`: notes go below the end marker.
//! Chamber of Manipulation {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}, Discard a card: Gain control of target creature until end of turn."
// End of the generated card header.
// Provisional (unread a6476727008a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChamberOfManipulation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::Control],
        Duration::EndOfTurn,
    ))])
    .card();
