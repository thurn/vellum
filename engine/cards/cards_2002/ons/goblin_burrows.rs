// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Burrows
//! Land
//!
//! {T}: Add {C}.
//! {1}{R}, {T}: Target Goblin creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread fb927a743993, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBurrows
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Goblin),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
