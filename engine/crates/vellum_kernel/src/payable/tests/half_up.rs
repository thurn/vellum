//! "Sacrifice half the lands you control, rounded up" ([`CostPart::sacrifice_half_up`]).

use super::*;
use vellum_card::CastingOption;

/// Only a spell pays it, as the one part of its cost that is not mana, and the spell keeps the
/// number as its X, so nothing else of the face may announce one.
#[test]
fn a_spell_sacrifices_half_its_permanents_beside_nothing_else() {
    const HALF: CostPart = CostPart::sacrifice_half_up(CREATURE);
    const fn spell(
        additional_cost: &'static [CostPart],
        casting: &'static [CastingOption],
        cost: ManaCost,
    ) -> Face {
        Face {
            additional_cost,
            casting,
            cost,
            ..Face::EMPTY
        }
    }
    const fn flashback(cost: ManaCost, parts: &'static [CostPart]) -> CastingOption {
        CastingOption::Flashback { cost, parts }
    }
    const ONE: ManaCost = ManaCost::generic(1);
    static ALONE: [Face; 1] = [spell(&[HALF], &[], ONE)];
    static FOR_MANA: [Face; 1] = [spell(&[HALF], &[flashback(ONE, &[])], ONE)];
    static IN_AN_OPTION: [Face; 1] = [spell(&[], &[flashback(ONE, &[HALF])], ONE)];
    static BESIDE_ANOTHER: [Face; 1] = [spell(&[HALF, SACRIFICE_A_CREATURE], &[], ONE)];
    static BESIDE_AN_OPTION: [Face; 1] = [spell(
        &[HALF],
        &[flashback(ONE, &[SACRIFICE_A_CREATURE])],
        ONE,
    )];
    static BESIDE_X: [Face; 1] = [spell(&[HALF], &[], ManaCost::X)];
    static BESIDE_AN_OPTIONAL_X: [Face; 1] = [spell(&[HALF], &[flashback(ManaCost::X, &[])], ONE)];
    let of = |faces| check(&CardDef { faces, ..FILLER });
    for allowed in [&ALONE, &FOR_MANA, &IN_AN_OPTION] {
        assert_eq!(of(allowed), Ok(()));
    }
    for refused in [
        &BESIDE_ANOTHER,
        &BESIDE_AN_OPTION,
        &BESIDE_X,
        &BESIDE_AN_OPTIONAL_X,
    ] {
        assert_eq!(of(refused), Err(Unpayable::Part(HALF)));
    }
    assert!(!supports(&HALF, CostContext::Activation));
}
