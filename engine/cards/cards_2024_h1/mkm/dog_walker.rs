// Generated from the card store by `just card header`: notes go below the end marker.
//! Dog Walker {R}{W}
//! Creature — Human Citizen, 3/1
//!
//! Vigilance
//! Disguise {R/W}{R/W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
//! When this creature is turned face up, create two tapped 1/1 white Dog creature tokens.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dog Walker
static DOG: CardDef = Token::DogToken.card();

pub static CARD: CardDef = Printed::DogWalker
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&create_tapped_tokens(you(), &DOG, 2)),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{R/W}{R/W}")))])
    .card()
    .creating(&[&DOG]);
