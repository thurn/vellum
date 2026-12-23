// Generated from the card store by `just card header`: notes go below the end marker.
//! Doc Ock, Sinister Scientist {4}{U}
//! Legendary Creature — Human Scientist Villain, 4/5
//!
//! As long as there are eight or more cards in your graveyard, Doc Ock has base power and toughness
//! 8/8.
//! As long as you control another Villain, Doc Ock has hexproof. (He can't be the target of spells
//! or abilities your opponents control.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The other Villains you control.
const OTHER_VILLAINS: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Villain),
    yours(),
])));

pub static CARD: CardDef = Printed::DocOckSinisterScientist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(8),
            )),
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(8),
                &Amount::Fixed(8),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&OTHER_VILLAINS)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();
