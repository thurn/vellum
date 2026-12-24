//! The one product that reads the colors of the cards used to craft a permanent one by one.

use super::checked;
use crate::{Ability, Cost, Malformed, Term};

/// "For each color among the exiled cards" names all five colors, so a product of some of them
/// has no words.
#[test]
fn mana_of_each_exiled_color_names_all_five() {
    const COLORS: &[Term; 5] = &Term::EACH_EXILED_COLOR;
    const ALL: &[Ability] = &[Ability::mana_of(Cost::TAP, COLORS)];
    const SOME: &[Ability] = &[Ability::mana_of(Cost::TAP, COLORS.split_at(4).0)];
    assert_eq!(checked(ALL), Ok(()));
    assert_eq!(checked(SOME), Err(Malformed::EachExiledColor));
}
