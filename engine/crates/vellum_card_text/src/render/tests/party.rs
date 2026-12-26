use crate::effect::build::{draw, unless, you};
use crate::render::render_ability;
use crate::{Ability, Amount, Cost, CostPart, Effect, Players};

/// Shepherd of Heroes' "you gain 2 life for each creature in your party". The factor is kept,
/// and another player's party isn't called "your party".
#[test]
fn life_for_each_party_member_keeps_its_factor_and_whose_party() {
    static YOURS: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Times(2, &Amount::Party(Players::You)),
    };
    static THEIRS: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Times(3, &Amount::Party(Players::ThatPlayer)),
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&YOURS)),
        "You gain 2 life for each creature in your party."
    );
    let theirs = render_ability(&Ability::spell().effect(&THEIRS));
    assert!(!theirs.contains("your party"), "{theirs}");
}

/// Concerted Defense's "unless its controller pays {1} plus an additional {1} for each
/// creature in your party". Another player's party is still defined as an X.
#[test]
fn a_cost_for_each_party_member_keeps_the_base_and_whose_party() {
    static DRAW: Effect = draw(you(), 1);
    static YOURS: Effect = unless(
        &DRAW,
        you(),
        Cost::part(&CostPart::GenericFor(&Amount::Plus(
            1,
            &Amount::Party(Players::You),
        ))),
    );
    static THEIRS: Effect = unless(
        &DRAW,
        you(),
        Cost::part(&CostPart::GenericFor(&Amount::Plus(
            1,
            &Amount::Party(Players::ThatPlayer),
        ))),
    );
    let yours = render_ability(&Ability::spell().effect(&YOURS));
    assert!(
        yours.contains("{1} plus an additional {1} for each creature in your party"),
        "{yours}"
    );
    let theirs = render_ability(&Ability::spell().effect(&THEIRS));
    assert!(!theirs.contains("your party"), "{theirs}");
}
