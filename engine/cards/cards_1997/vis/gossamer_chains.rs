// Generated from the card store by `just card header`: notes go below the end marker.
//! Gossamer Chains {W}{W}
//! Enchantment
//!
//! Return this enchantment to its owner's hand: Prevent all combat damage that would be dealt by
//! target unblocked creature this turn.
// End of the generated card header.
// Provisional (unread 0c148f038ef8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GossamerChains
    .abilities(
        &[Ability::activated(Cost::of_parts(&[CostPart::RETURN_THIS]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]),
            ))
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            ))],
    )
    .card();
