// Generated from the card store by `just card header`: notes go below the end marker.
//! Descendants' Path {2}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, reveal the top card of your library. If it's a creature card
//! that shares a creature type with a creature you control, you may cast it without paying its mana
//! cost. If you don't cast it, put it on the bottom of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE: Filter = Filter::All(&[creature(), yours()]);

const TO_BOTTOM: Effect = put_into_library(those(), LibraryPosition::Bottom);

static REVEAL_AND_CAST: Effect = sequence(&[
    reveal(top_of_library(&Players::You, 1)),
    if_else(
        Condition::Is(
            those(),
            Filter::All(&[creature(), Filter::SharesCreatureTypeWith(&YOUR_CREATURE)]),
        ),
        &sequence(&[
            may_cast_on(you(), those(), &CastTerms::FREE),
            if_then(Condition::Not(&Condition::Did), &TO_BOTTOM),
        ]),
        &TO_BOTTOM,
    ),
]);

pub static CARD: CardDef = Printed::DescendantsPath
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&REVEAL_AND_CAST),
    ])
    .card();
