// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Foundry
//! Land
//!
//! {T}: Add {C}.
//! {2}: This land becomes a 2/2 Assembly-Worker artifact creature until end of turn. It's still a
//! land.
//! {1}, {T}: Target attacking Assembly-Worker gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread d283a4f693c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasFoundry
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::AssemblyWorker),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::AssemblyWorker), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
