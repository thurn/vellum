// Generated from the card store by `just card header`: notes go below the end marker.
//! Adversary by Algorithm {2}{G}
//! Sorcery
//!
//! Create a 3/3 colorless Illusion artifact creature token.
//! Beam me up {3}{G} (You may cast this card from your graveyard for {3}{G} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Adversary by Algorithm
static ILLUSION: CardDef = Token::IllusionTokenC.card();

pub static CARD: CardDef = Printed::AdversaryByAlgorithm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ILLUSION, 1))])
    .casting(&[CastingOption::beam_me_up(mana("{3}{G}"))])
    .card()
    .creating(&[&ILLUSION]);
