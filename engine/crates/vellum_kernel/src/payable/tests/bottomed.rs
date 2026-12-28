//! A cost that puts its permanent on the bottom of a library.

use vellum_card::{Cost, CostPart};

use super::{SACRIFICE_A_CREATURE, Unpayable, ability, activated};

/// "Put this creature on the bottom of its owner's library" is a permanent's or a graveyard card's,
/// of an ability that chooses nothing else to pay with.
#[test]
fn a_permanent_or_a_graveyard_card_goes_to_the_bottom_of_a_library_beside_nothing_chosen() {
    static ALONE: &[CostPart] = &[CostPart::TAP, CostPart::BOTTOM];
    static BESIDE_CHOSEN: &[CostPart] = &[SACRIFICE_A_CREATURE, CostPart::BOTTOM];
    let of = |parts| activated(Cost::of_parts(parts));
    let refused = Err(Unpayable::Part(CostPart::BOTTOM));
    assert_eq!(ability(&of(ALONE)), Ok(()));
    assert_eq!(ability(&of(&[CostPart::BOTTOM]).in_graveyard()), Ok(()));
    assert_eq!(ability(&of(ALONE).in_hand()), refused);
    assert_eq!(ability(&of(BESIDE_CHOSEN)), refused);
}
