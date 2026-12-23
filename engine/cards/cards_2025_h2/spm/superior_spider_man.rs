// Generated from the card store by `just card header`: notes go below the end marker.
//! Superior Spider-Man {2}{U}{B}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Mind Swap — You may have Superior Spider-Man enter as a copy of any creature card in a
//! graveyard, except his name is Superior Spider-Man and he's a 4/4 Spider Human Hero in addition
//! to his other types. When you do, exile that card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The copy keeps none of his own abilities, so "When you do" is linked to the choice he made as
/// he entered. A copied card that has left the graveyard by then is not exiled.
pub static CARD: CardDef = Printed::SuperiorSpiderMan
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy_of_card(
            &creature(),
            Some(ExceptIx::new(0)),
            Some(AbilityIx::new(1)),
        )),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&exile(that_card())),
    ])
    .excepts(&[CopyException(&[
        CopyChange::Name(Card::SuperiorSpiderMan),
        CopyChange::PowerToughness(4, 4),
        CopyChange::AddSubtype(Subtype::Spider),
        CopyChange::AddSubtype(Subtype::Human),
        CopyChange::AddSubtype(Subtype::Hero),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Mind Swap")])
    .card();
