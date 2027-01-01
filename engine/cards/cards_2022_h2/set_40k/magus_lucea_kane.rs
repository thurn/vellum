// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus Lucea Kane {1}{G}{U}{R}
//! Legendary Creature — Human Tyranid Wizard, 1/1
//!
//! Spiritual Leader — At the beginning of combat on your turn, put a +1/+1 counter on target
//! creature.
//! Psychic Stimulus — {T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost or
//! activate an ability with {X} in its activation cost this turn, copy that spell or ability. You
//! may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "When you next cast a spell with {X} in its mana cost or activate an ability with {X} in its
/// activation cost this turn": one delayed ability that whichever happens first triggers. A spell
/// or ability without {X} neither triggers nor uses it up.
const NEXT_WITH_X: Trigger = Trigger::casts(Players::You, Filter::Any)
    .next_this_turn()
    .also(&const { Trigger::activates_with_x(Players::You).next_this_turn() });

pub static CARD: CardDef = Printed::MagusLuceaKane
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::of(ManaColor::Colorless, 2)),
                delay(2),
            ]),
        ),
        Ability::triggered(&NEXT_WITH_X)
            .only_if(&Condition::ActivationCostHasX)
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Spiritual Leader"),
        FlavorWord::new(1, "Psychic Stimulus"),
    ])
    .card();
