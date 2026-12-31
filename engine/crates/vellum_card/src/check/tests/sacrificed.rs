//! Reading the numbers of what an earlier instruction sacrificed (see CR 608.2h).

use super::checked;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::cost::{Cost, CostPart};
use crate::counter::CounterKind;
use crate::effect::build::{
    add_counters, creature, draw, if_then, may, may_pay_cost, sacrifice, sequence, target, this,
    those, unless, you,
};
use crate::effect::{Amount, Condition, Effect, Objects};

const fn spell(effect: &'static Effect) -> [Ability; 1] {
    [Ability::spell()
        .effect(effect)
        .targeting(&[super::A_CREATURE])]
}

/// The numbers a permanent had before it was sacrificed are those of [`Objects::Sacrificed`].
/// What the instruction before did not sacrifice is read as it is.
#[test]
fn the_numbers_of_what_was_sacrificed_are_not_read_of_those() {
    const COUNTERS: Amount = Amount::Counters(those(), CounterKind::PlusOne);
    const GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: COUNTERS,
    };
    const GAIN_KEPT: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Counters(Objects::Sacrificed, CounterKind::PlusOne),
    };
    const AFTER: &[Ability] = &spell(&sequence(&[sacrifice(this()), GAIN]));
    const IF_YOU_DO: &[Ability] = &spell(&sequence(&[
        may(you(), &sacrifice(this())),
        if_then(Condition::Did, &sequence(&[GAIN, draw(you(), 1)])),
    ]));
    const KEPT: &[Ability] = &spell(&sequence(&[sacrifice(this()), GAIN_KEPT]));
    const AFTER_ANOTHER: &[Ability] = &spell(&sequence(&[
        sacrifice(this()),
        add_counters(target(), CounterKind::PlusOne, 1),
        GAIN,
    ]));
    assert_eq!(checked(AFTER), Err(Malformed::ReadsSacrificed));
    assert_eq!(checked(IF_YOU_DO), Err(Malformed::ReadsSacrificed));
    assert_eq!(checked(KEPT), Ok(()));
    assert_eq!(checked(AFTER_ANOTHER), Ok(()));
}

/// "The sacrificed creature" of a cost is not an earlier instruction's: nothing is kept of it, and
/// its numbers would read as 0.
#[test]
fn nothing_is_read_of_what_no_earlier_instruction_can_sacrifice() {
    const GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Power(Objects::Sacrificed),
    };
    const ALONE: &[Ability] = &spell(&GAIN);
    const BEFORE: &[Ability] = &spell(&sequence(&[GAIN, sacrifice(this())]));
    const AFTER: &[Ability] = &spell(&sequence(&[sacrifice(this()), GAIN]));
    const AFTER_OPTIONAL: &[Ability] = &spell(&sequence(&[
        may(you(), &sacrifice(this())),
        if_then(Condition::Did, &GAIN),
    ]));
    assert_eq!(checked(ALONE), Err(Malformed::NothingSacrificed));
    assert_eq!(checked(BEFORE), Err(Malformed::NothingSacrificed));
    assert_eq!(checked(AFTER), Ok(()));
    assert_eq!(checked(AFTER_OPTIONAL), Ok(()));

    // A cost paid as the effect resolves is kept, but not one paid to stop an "unless".
    const COST: Cost = Cost::of_parts(&[CostPart::sacrifice(creature())]);
    const PAID: &[Ability] = &spell(&sequence(&[may_pay_cost(you(), COST), GAIN]));
    const UNLESS: &[Ability] = &spell(&sequence(&[unless(&draw(you(), 1), you(), COST), GAIN]));
    assert_eq!(checked(PAID), Ok(()));
    assert_eq!(checked(UNLESS), Err(Malformed::NothingSacrificed));
}
