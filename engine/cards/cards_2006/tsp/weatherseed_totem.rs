// Generated from the card store by `just card header`: notes go below the end marker.
//! Weatherseed Totem {3}
//! Artifact
//!
//! {T}: Add {G}.
//! {2}{G}{G}{G}: This artifact becomes a 5/3 green Treefolk artifact creature with trample until
//! end of turn.
//! When this artifact is put into a graveyard from the battlefield, if it was a creature, return
//! this card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeatherseedTotem
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::mana(mana("{2}{G}{G}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Treefolk),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(Objects::TriggeredOn, creature()))
            .effect(&return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
