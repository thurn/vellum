use super::*;

static DRAW_THAT_MANY: Effect = Effect::Draw {
    player: Players::You,
    count: Amount::ThatMany,
};
static DRAW_ONE_FIRST: Effect = sequence(&[draw(Players::You, 1), DRAW_THAT_MANY]);
static FIRST: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS).effect(&DRAW_THAT_MANY)];
static LATER: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS).effect(&DRAW_ONE_FIRST)];

#[test]
fn a_triggered_ability_has_no_that_many_before_its_first_instruction() {
    assert_eq!(checked(&FIRST), Err(Malformed::UncountedThatMany));
    assert_eq!(checked(&LATER), Ok(()));
}
