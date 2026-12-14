//! A cost that mills makes an ability no mana ability (CR 605.1a).

use crate::ability::Ability;
use crate::check::Malformed;
use crate::cost::{Cost, CostPart};
use crate::definition::{CardDef, Face, Shape};
use crate::mana::{ManaColor, ManaCost, ManaSet};

fn check(ability: Ability) -> Result<(), Malformed> {
    let abilities: &'static [Ability] = Box::leak(Box::new([ability]));
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(abilities)));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

#[test]
fn a_mana_ability_may_not_mill_but_an_activated_one_may() {
    const MILL: Cost = Cost::of(ManaCost::NONE, &[CostPart::TAP, CostPart::Mill(1)]);
    assert_eq!(
        check(Ability::mana(MILL, ManaSet::one(ManaColor::Colorless))),
        Err(Malformed::MillingManaAbility)
    );
    assert_eq!(check(Ability::activated(MILL)), Ok(()));
    assert_eq!(
        check(Ability::mana(
            Cost::of(ManaCost::generic(2), &[CostPart::UNTAP]),
            ManaSet::any_color(1)
        )),
        Ok(())
    );
}
