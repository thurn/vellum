// Generated from the card store by `just card header`: notes go below the end marker.
//! Roost of Drakes {U}
//! Enchantment
//!
//! Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
//! When this enchantment enters, if it was kicked, create a 2/2 blue Drake creature token with
//! flying.
//! Whenever you cast a kicked spell, create a 2/2 blue Drake creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAKE: CardDef = Token::DrakeToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RoostOfDrakes
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&create_tokens(you(), &DRAKE, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked))
            .effect(&create_tokens(you(), &DRAKE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&DRAKE]);
