// Generated from the card store by `just card header`: notes go below the end marker.
//! Elrond, Master of Healing {2}{G}{U}
//! Legendary Creature — Elf Noble, 4/4
//!
//! Whenever you scry, put a +1/+1 counter on each of up to X target creatures, where X is the
//! number of cards looked at while scrying this way.
//! Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell or
//! ability an opponent controls, you may draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
)
.whose(Players::EachOpponent);

const SCRY_TRIGGER: Trigger = Trigger::scries(Players::You);
const SCRY_TARGETS: TargetSpec = TargetSpec::up_to_carried(TargetKind::Permanent, creature());

pub static CARD: CardDef = Printed::ElrondMasterOfHealing
    .abilities(&[
        Ability::triggered(&SCRY_TRIGGER)
            .target(&SCRY_TARGETS)
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
