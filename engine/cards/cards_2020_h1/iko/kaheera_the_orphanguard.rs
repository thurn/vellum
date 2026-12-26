// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaheera, the Orphanguard {1}{G/W}{G/W}
//! Legendary Creature — Cat Beast, 3/2
//!
//! Companion — Each creature card in your starting deck is a Cat, Elemental, Nightmare, Dinosaur,
//! or Beast card. (If this card is your chosen companion, you may put it into your hand from
//! outside the game for {3} as a sorcery.)
//! Vigilance
//! Each other creature you control that's a Cat, Elemental, Nightmare, Dinosaur, or Beast gets
//! +1/+1 and has vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HER_KINDS: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Cat),
    Filter::Subtype(Subtype::Elemental),
    Filter::Subtype(Subtype::Nightmare),
    Filter::Subtype(Subtype::Dinosaur),
    Filter::Subtype(Subtype::Beast),
]);

pub static CARD: CardDef = Printed::KaheeraTheOrphanguard
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::companion(&DeckCondition {
            each: Filter::Types(Types::CREATURE),
            has: HER_KINDS,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                HER_KINDS,
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card();
