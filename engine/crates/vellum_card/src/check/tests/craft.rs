//! The one product that reads the colors of the cards used to craft a permanent one by one.

use super::checked;
use crate::prelude::{Chosen, CostPart, Filter, Subtype};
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

/// "A Dinosaur, a Merfolk, a Pirate, and a Vampire" is four kinds, the most the rules match objects
/// to, and one kind is what `Chosen::materials` says.
#[test]
fn materials_of_each_name_two_to_four_kinds() {
    const KINDS: &[Filter] = &[
        Filter::Subtype(Subtype::Dinosaur),
        Filter::Subtype(Subtype::Merfolk),
        Filter::Subtype(Subtype::Pirate),
        Filter::Subtype(Subtype::Vampire),
        Filter::Subtype(Subtype::Gnome),
    ];
    const ONE: &[Ability] = &[Ability::craft(Cost::of_parts(&CostPart::craft(
        Chosen::materials_of_each(KINDS.split_at(1).0),
    )))];
    const FOUR: &[Ability] = &[Ability::craft(Cost::of_parts(&CostPart::craft(
        Chosen::materials_of_each(KINDS.split_at(4).0),
    )))];
    const FIVE: &[Ability] = &[Ability::craft(Cost::of_parts(&CostPart::craft(
        Chosen::materials_of_each(KINDS),
    )))];
    assert_eq!(checked(ONE), Err(Malformed::Craft));
    assert_eq!(checked(FOUR), Ok(()));
    assert_eq!(checked(FIVE), Err(Malformed::Craft));
}
