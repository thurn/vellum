// Generated from the card store by `just card header`: notes go below the end marker.
//! Chameleon, Master of Disguise {3}{U}
//! Legendary Creature — Human Shapeshifter Villain, 2/3
//!
//! You may have Chameleon enter as a copy of a creature you control, except his name is Chameleon,
//! Master of Disguise.
//! Mayhem {2}{U} (You may cast this card from your graveyard for {2}{U} if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChameleonMasterOfDisguise
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &creature_you_control(),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[CopyChange::Name(
        Card::ChameleonMasterOfDisguise,
    )])])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{2}{U}"))])
    .card();
