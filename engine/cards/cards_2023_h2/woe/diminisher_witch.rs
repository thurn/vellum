// Generated from the card store by `just card header`: notes go below the end marker.
//! Diminisher Witch {2}{U}
//! Creature — Human Warlock, 3/2
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! When this creature enters, if it was bargained, create a Cursed Role token attached to target
//! creature an opponent controls. (If you control another Role on it, put that one into the
//! graveyard. Enchanted creature is 1/1.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CURSED_ROLE, create_role};

pub static CARD: CardDef = Printed::DiminisherWitch
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Bargain))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&Effect::Keyword(&create_role(&CURSED_ROLE, target())))])
    .casting(&[CastingOption::Bargain])
    .card()
    .creating(&[&CURSED_ROLE]);
