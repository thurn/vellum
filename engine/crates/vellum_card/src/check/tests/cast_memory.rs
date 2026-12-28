//! What a spell remembers of its casting is asked only where something remembers it
//! ([`Condition::AsCast`], [`Amount::AsCast`], [`Amount::ModesChosen`]).

use super::checked;
use crate::CounterKind;
use crate::ability::{Ability, Modal, Mode, ModeCount};
use crate::continuous::{Governed, Replacement, RuleChange, When};
use crate::cost::{CastingKind, CastingOption};
use crate::definition::{CardDef, Face, Shape};
use crate::effect::build::{draw, if_then, you};
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;
use crate::trigger::Trigger;

static DRAW: Effect = draw(you(), 1);
static ON_YOUR_TURN: Effect = if_then(Condition::AsCast(&Condition::TurnOf(Players::You)), &DRAW);
/// Whether an instruction before did anything, which nothing had as the spell was cast.
static AFTER_ANOTHER: Effect = if_then(Condition::AsCast(&Condition::Did), &DRAW);

static OF_A_SPELL: [Ability; 1] = [Ability::spell().effect(&ON_YOUR_TURN)];
static OF_A_TRIGGER: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS).effect(&ON_YOUR_TURN)];
/// "When this enters, if it was your turn as you cast it, draw a card."
static OF_AN_ENTERING: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .only_if(&Condition::AsCast(&Condition::TurnOf(Players::You)))
    .effect(&DRAW)];
static OF_A_DEATH: [Ability; 1] = [Ability::triggered(&Trigger::DIES)
    .only_if(&Condition::AsCast(&Condition::TurnOf(Players::You)))
    .effect(&DRAW)];
static OF_A_RESOLUTION: [Ability; 1] = [Ability::spell().effect(&AFTER_ANOTHER)];
static PAID_OR_AS_CAST: Condition = Condition::Any(&[
    Condition::Paid(CastingKind::Additional),
    Condition::AsCast(&Condition::TurnOf(Players::You)),
]);
static PAID_INSIDE_SNAPSHOT: Condition =
    Condition::AsCast(&Condition::Paid(CastingKind::Additional));
static RESOLUTION_INSIDE_ENTERS: Condition = Condition::Any(&[
    Condition::Paid(CastingKind::Additional),
    Condition::AsCast(&Condition::Did),
]);
static MUTABLE_SIBLING_ON_ENTERS: Condition = Condition::Any(&[
    Condition::TurnOf(Players::You),
    Condition::AsCast(&Condition::TurnOf(Players::You)),
]);
static CANT_BE_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Counter(Objects::This),
    when: When::Never,
};
static OF_ENTERS_WITH_PAID_OR_AS_CAST: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .only_if(&PAID_OR_AS_CAST)
    .effect(&DRAW)];
static OF_ENTERS_REPLACEMENT: [Ability; 1] = [Ability::replacing(
    &Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::Fixed(1)),
)
.only_if(&PAID_OR_AS_CAST)];
static OF_CANT_BE_COUNTERED: [Ability; 1] =
    [Ability::rule_change(&CANT_BE_COUNTERED).only_if(&PAID_OR_AS_CAST)];
static OF_PAID_INSIDE_SNAPSHOT: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .only_if(&PAID_INSIDE_SNAPSHOT)
    .effect(&DRAW)];
static OF_RESOLUTION_INSIDE_ENTERS: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .only_if(&RESOLUTION_INSIDE_ENTERS)
    .effect(&DRAW)];
static OF_MUTABLE_SIBLING_ON_ENTERS: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
    .only_if(&MUTABLE_SIBLING_ON_ENTERS)
    .effect(&DRAW)];
static OF_DEATH_WITH_PAID_OR_AS_CAST: [Ability; 1] = [Ability::triggered(&Trigger::DIES)
    .only_if(&PAID_OR_AS_CAST)
    .effect(&DRAW)];

static ADDITIONAL: [CastingOption; 1] = [CastingOption::Additional {
    cost: ManaCost::NONE,
    parts: &[],
}];

fn checked_with_additional(abilities: &'static [Ability]) -> crate::check::Checked {
    let face: &'static Face = Box::leak(Box::new(
        Face::EMPTY.casting(&ADDITIONAL).abilities(abilities),
    ));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

#[test]
fn only_a_spell_or_an_enters_abilitys_if_asks_what_held_as_it_was_cast() {
    assert_eq!(checked(&OF_A_SPELL), Ok(()));
    assert_eq!(checked(&OF_AN_ENTERING), Ok(()));
    assert_eq!(
        checked_with_additional(&OF_ENTERS_WITH_PAID_OR_AS_CAST),
        Ok(())
    );
    assert_eq!(checked_with_additional(&OF_ENTERS_REPLACEMENT), Ok(()));
    assert_eq!(checked_with_additional(&OF_CANT_BE_COUNTERED), Ok(()));
    assert!(checked(&OF_A_DEATH).is_err());
    assert!(checked(&OF_A_TRIGGER).is_err());
    assert!(checked(&OF_A_RESOLUTION).is_err());
    assert!(checked_with_additional(&OF_PAID_INSIDE_SNAPSHOT).is_err());
    assert!(checked_with_additional(&OF_RESOLUTION_INSIDE_ENTERS).is_err());
    assert!(checked_with_additional(&OF_MUTABLE_SIBLING_ON_ENTERS).is_err());
    assert!(checked_with_additional(&OF_DEATH_WITH_PAID_OR_AS_CAST).is_err());
}

static CARDS_IN_HAND: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::You,
    filter: Filter::Any,
});
static COUNTED: Effect = Effect::Draw {
    player: Players::You,
    count: Amount::AsCast(&CARDS_IN_HAND),
};
/// How much an instruction before did, which was nothing as the spell was cast.
static COUNTED_LATER: Effect = Effect::Draw {
    player: Players::You,
    count: Amount::AsCast(&Amount::ThatMany),
};
static SPELL_COUNTS: [Ability; 1] = [Ability::spell().effect(&COUNTED)];
static TRIGGER_COUNTS: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS).effect(&COUNTED)];
static RESOLUTION_COUNTS: [Ability; 1] = [Ability::spell().effect(&COUNTED_LATER)];

#[test]
fn only_a_spell_counts_what_there_was_as_it_was_cast() {
    assert_eq!(checked(&SPELL_COUNTS), Ok(()));
    assert!(checked(&TRIGGER_COUNTS).is_err());
    assert!(checked(&RESOLUTION_COUNTS).is_err());
}

static UP_TO: Modal = Modal::choose(
    ModeCount::up_to(&Amount::ModesChosen, 2),
    &[Mode::new(&DRAW, &[]), Mode::new(&DRAW, &[])],
);
static CASTS: [Ability; 1] =
    [Ability::triggered(&Trigger::casts(you(), Filter::Modal)).choosing(&UP_TO)];
static ENTERS: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS).choosing(&UP_TO)];
static DRAWS: [Ability; 1] = [
    Ability::triggered(&Trigger::casts(you(), Filter::Modal)).effect(&Effect::Draw {
        player: Players::You,
        count: Amount::ModesChosen,
    }),
];

#[test]
fn only_a_cast_trigger_that_chooses_up_to_it_reads_the_modes_of_the_spell() {
    assert_eq!(checked(&CASTS), Ok(()));
    assert!(checked(&ENTERS).is_err());
    assert!(checked(&DRAWS).is_err());
}

const TRIGGERING_X: Effect = Effect::Draw {
    player: Players::You,
    count: Amount::TriggeringX,
};
static X_OF_A_SPELL_CAST: [Ability; 1] =
    [Ability::triggered(&Trigger::casts(you(), Filter::ManaCostHasX)).effect(&TRIGGERING_X)];
static X_OF_NO_SPELL: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS).effect(&TRIGGERING_X)];
static X_AS_IT_RESOLVES: [Ability; 1] = [Ability::spell().effect(&TRIGGERING_X)];

#[test]
fn only_a_cast_trigger_reads_the_x_of_the_spell_it_triggered_on() {
    assert_eq!(checked(&X_OF_A_SPELL_CAST), Ok(()));
    assert!(checked(&X_OF_NO_SPELL).is_err());
    assert!(checked(&X_AS_IT_RESOLVES).is_err());
}
