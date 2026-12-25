// Generated from the card store by `just card header`: notes go below the end marker.
//! Jabari's Banner {2}
//! Artifact
//!
//! {1}, {T}: Target creature gains flanking until end of turn. (Whenever a creature without
//! flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// End of the generated card header.
// Provisional (unread 5c5fe766d4a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JabarisBanner
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLANKING),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ))],
    )
    .grants(&[Ability::flanking()])
    .card();
