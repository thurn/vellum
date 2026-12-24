// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkmoth Nexus
//! Land
//!
//! {T}: Add {C}.
//! {1}: This land becomes a 1/1 Phyrexian Blinkmoth artifact creature with flying and infect until
//! end of turn. It's still a land. (It deals damage to creatures in the form of -1/-1 counters and
//! to players in the form of poison counters.)
// End of the generated card header.
// Provisional (unread afd2c8eeb055, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InkmothNexus
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::INFECT)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Phyrexian),
                Modification::AddSubtype(Subtype::Blinkmoth),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
