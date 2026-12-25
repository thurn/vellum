// Generated from the card store by `just card header`: notes go below the end marker.
//! Eiganjo Castle
//! Legendary Land
//!
//! {T}: Add {W}.
//! {W}, {T}: Prevent the next 2 damage that would be dealt to target legendary creature this turn.
// End of the generated card header.
// Provisional (unread 57b2166a36aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EiganjoCastle
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&prevent_next_damage(Recipients::Permanents(target()), 2)),
    ])
    .card();
