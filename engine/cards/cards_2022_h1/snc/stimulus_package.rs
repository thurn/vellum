// Generated from the card store by `just card header`: notes go below the end marker.
//! Stimulus Package {2}{R}{G}
//! Enchantment
//!
//! When this enchantment enters, create two Treasure tokens. (They're artifacts with "{T},
//! Sacrifice this token: Add one mana of any color.")
//! Sacrifice a Treasure: Create a 1/1 green and white Citizen creature token.
// End of the generated card header.
// Provisional (unread 34776887c39b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stimulus Package
use crate::tokens::TREASURE;
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::StimulusPackage
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Treasure,
        ))]))
        .effect(&create_tokens(you(), &CITIZEN, 1)),
    ])
    .card()
    .creating(&[&CITIZEN, &TREASURE]);
