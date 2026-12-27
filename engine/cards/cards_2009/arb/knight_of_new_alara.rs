// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of New Alara {2}{G}{W}
//! Creature — Human Knight, 2/2
//!
//! Each other multicolored creature you control gets +1/+1 for each of its colors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each of its colors": those of the creature that gets the bonus.
static ITS_COLORS: Amount = Amount::ColorsOf(Objects::Those);

pub static CARD: CardDef = Printed::KnightOfNewAlara
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Multicolored,
            Filter::Types(Types::CREATURE),
            yours(),
        ]))),
        condition: None,
        modifications: &[Modification::plus_pt_by(&ITS_COLORS, &ITS_COLORS)],
    })])
    .card();
