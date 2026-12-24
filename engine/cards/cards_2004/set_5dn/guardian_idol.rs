// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Idol {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {C}.
//! {2}: This artifact becomes a 2/2 Golem artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread b156f74e81c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianIdol
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Golem),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
