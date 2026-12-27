// Generated from the card store by `just card header`: notes go below the end marker.
//! Kheru Spellsnatcher {3}{U}
//! Creature — Snake Wizard, 3/3
//!
//! Morph {4}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, counter target spell. If that spell is countered this way,
//! exile it instead of putting it into its owner's graveyard. You may cast that card without paying
//! its mana cost for as long as it remains exiled.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KheruSpellsnatcher
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{U}{U}")))])
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter_and_exile(target()),
            permit_cast(you(), those(), Duration::Indefinite, CastTerms::FREE),
        ]))])
    .card();
