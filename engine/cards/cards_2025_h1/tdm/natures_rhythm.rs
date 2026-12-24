// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Rhythm {X}{G}{G}
//! Sorcery
//!
//! Search your library for a creature card with mana value X or less, put it onto the battlefield,
//! then shuffle.
//! Harmonize {X}{G}{G}{G}{G} (You may cast this card from your graveyard for its harmonize cost.
//! You may tap a creature you control to reduce that cost by an amount of generic mana equal to its
//! power. Then exile this spell.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesRhythm
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
        Found::OntoBattlefield,
    ))])
    .casting(&[CastingOption::harmonize(mana("{X}{G}{G}{G}{G}"))])
    .card();
