// Generated from the card store by `just card header`: notes go below the end marker.
//! Day of the Moon {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II, III — Choose a creature card name, then goad all creatures with a name chosen for this
//! enchantment. (Until your next turn, they attack each combat if able and attack a player other
//! than you if able.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE: Filter = creature();

/// Each chapter's name joins those the earlier chapters chose.
static NAME_AND_GOAD: Effect = sequence(&[
    choose_name_among(you(), &CREATURE),
    Effect::LinkChosen,
    Effect::Keyword(&KeywordEffect::Designation(
        DesignationEffect::GoadNamedHere,
    )),
]);

pub static CARD: CardDef = Printed::DayOfTheMoon
    .abilities(&[Ability::chapters::<1, 3>().effect(&NAME_AND_GOAD)])
    .card();
