// Generated from the card store by `just card header`: notes go below the end marker.
//! Rasputin Dreamweaver {4}{W}{U}
//! Legendary Creature — Human Wizard, 4/1
//!
//! Rasputin enters with seven dream counters on it.
//! Remove a dream counter from Rasputin: Add {C}.
//! Remove a dream counter from Rasputin: Prevent the next 1 damage that would be dealt to Rasputin
//! this turn.
//! At the beginning of your upkeep, if Rasputin started the turn untapped, put a dream counter on
//! it.
//! Rasputin can't have more than seven dream counters on it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RasputinDreamweaver
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Dream,
            &Amount::Fixed(7),
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::RemoveCounter(Some(
                CounterKind::Dream,
            )))]),
            ManaSet::of(ManaColor::Colorless, 1),
        ),
        Ability::activated(Cost::of_parts(&[CostPart::This(
            CostAction::RemoveCounter(Some(CounterKind::Dream)),
        )]))
        .effect(&prevent_next_damage(Recipients::Permanents(this()), 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::StartedTurnUntapped(Objects::This))
            .effect(&add_counters(this(), CounterKind::Dream, 1)),
        Ability::rule_change(&const { RuleChange::counters_at_most(CounterKind::Dream, 7) }),
    ])
    .wordings(&[
        Wording::of(0).short_name(),
        Wording::of(1).short_name(),
        Wording::of(2).short_name(),
        Wording::of(3).short_name().refers(&[(0, Reference::It)]),
        Wording::of(4).short_name(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
