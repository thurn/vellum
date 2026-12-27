// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Totem {3}
//! Artifact
//!
//! {T}: Add {B}.
//! {2}{B}: This artifact becomes a 5/5 black Phyrexian Horror artifact creature with trample until
//! end of turn.
//! Whenever this permanent is dealt damage, if it's a creature, sacrifice that many permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianTotem
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::SetColors(Colors::BLACK),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Phyrexian),
                Modification::AddSubtype(Subtype::Horror),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .effect(&Effect::SacrificeChosen {
                player: you(),
                filter: Filter::Any,
                count: Amount::Carried,
                distinct_types: Types::NONE,
                other: false,
            })
            .only_if(&Condition::Is(this(), Filter::Types(Types::CREATURE))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
