// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Hours {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, put a +1/+1 counter on it.
//! Whenever equipped creature deals combat damage, roll a d12. If the result is greater than the
//! damage dealt or the result is 12, double the number of +1/+1 counters on that creature.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject, TriggerEvent};

/// "Roll a d12. If the result is greater than the damage dealt or the result is 12, double the
/// number of +1/+1 counters on that creature."
static HOURS: Effect = sequence(&[
    Effect::roll_d(12, &[]),
    if_then(
        Condition::Any(&[
            Condition::Compare(Amount::ThatMany, Comparison::MoreThan, Amount::Carried),
            Condition::Compare(Amount::ThatMany, Comparison::Equal, Amount::Fixed(12)),
        ]),
        &double_counters(Objects::AttachedTo, CounterKind::PlusOne),
    ),
]);

pub static CARD: CardDef = Printed::SwordOfHours
    .abilities(&[
        Ability::triggered(&const { Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo) })
            .effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Anything,
        ))
        .effect(&HOURS),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWORD: &str = Card::SwordOfHours;
    const BEARS: &str = Card::GrizzlyBears;
    const BATTLE: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Forest, Card::Forest, BEARS, SWORD]);
    const ATTACK: [Action; 5] = [
        ME.activates(SWORD, 2),
        ME.targets(BEARS),
        Resolve,
        ME.attacks_with(BEARS),
        ME.done_attacking(),
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The Bears have one counter as they deal 3 damage.
        BATTLE
            .titled("Sword of Hours doubles the counters when the result beats the damage")
            .rolls(&[4])
            .actions(&[
                ATTACK[0],
                ATTACK[1],
                ATTACK[2],
                ATTACK[3],
                ATTACK[4],
                Resolve,
                THEM.life(17),
                Resolve,
            ]),
        BATTLE
            .titled("Sword of Hours leaves the counter when the result equals the damage")
            .rolls(&[3])
            .actions(&[
                ATTACK[0],
                ATTACK[1],
                ATTACK[2],
                ATTACK[3],
                ATTACK[4],
                Resolve,
                THEM.life(17),
                Resolve,
            ]),
    ];
}
