// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderous Debut {6}{G}{G}
//! Sorcery
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Look at the top twenty cards of your library. You may reveal up to two creature cards from among
//! them. If this spell was bargained, put the revealed cards onto the battlefield. Otherwise, put
//! the revealed cards into your hand. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONTO_THE_BATTLEFIELD: Choose = Choose {
    count: 2,
    up_to: true,
    filter: creature(),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

static INTO_HAND: Choose = Choose {
    count: 2,
    up_to: true,
    filter: creature(),
    to: PutTo::Hand { reveal: true },
    different: None,
};

pub static CARD: CardDef = Printed::ThunderousDebut
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Bargain),
        &Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(20),
            take: Taken::Choose(&ONTO_THE_BATTLEFIELD),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Shuffled,
        },
        &Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(20),
            take: Taken::Choose(&INTO_HAND),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Shuffled,
        },
    ))])
    .casting(&[CastingOption::Bargain])
    .card();
