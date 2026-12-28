// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul War Plow {4}
//! Artifact
//!
//! Creatures you control have trample.
//! {1}{R}{G}: This artifact becomes a 4/4 Juggernaut artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread d8dcf611813b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulWarPlow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::activated(Cost::mana(mana("{1}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Juggernaut),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
