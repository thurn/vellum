// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Rebirth {1}{G}
//! Instant
//!
//! Until end of turn, target creature gains "When this creature dies, return it to its owner's
//! hand."
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerdantRebirth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard()))
    ])
    .card();
