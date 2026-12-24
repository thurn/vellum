// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Factory
//! Land
//!
//! {T}: Add {C}.
//! {1}: This land becomes a 2/2 Assembly-Worker artifact creature until end of turn. It's still a
//! land.
//! {T}: Target Assembly-Worker creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread b80884f5c04a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasFactory
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::AssemblyWorker),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::AssemblyWorker),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
