// Generated from the card store by `just card header`: notes go below the end marker.
//! Ian the Reckless {1}{R}
//! Legendary Creature — Human Warrior, 2/1
//!
//! Whenever Ian the Reckless attacks, if it's modified, you may have it deal damage equal to its
//! power to you and any target. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const HIS_POWER: Amount = Amount::Power(Objects::This);

pub static CARD: CardDef = Printed::IanTheReckless
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Is(Objects::This, Filter::Modified))
        .target(&TargetSpec::any_target())
        .effect(&may(
            you(),
            &Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::Players(you()), HIS_POWER),
                    (Recipients::target(SpecIx::new(0)), HIS_POWER),
                ],
            }),
        ))])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IAN: &str = Card::IanTheReckless;

    pub const SCENARIOS: &[Scenario] = &[
        // Ian, a 3/2 with the counter, deals 3 to each at once, then 3 more in combat.
        Scenario::new("Ian the Reckless deals damage equal to his power to you and a target")
            .permanents(P0, &[Permanent::new(IAN).counters(CounterKind::PlusOne, 1)])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(IAN),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                // His 3 in combat follow at once.
                ME.life(17),
                THEM.life(14),
            ]),
        Scenario::new("Ian the Reckless unmodified does not trigger")
            .battlefield(P0, &[IAN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(IAN),
                stack(0),
                ME.life(20),
            ]),
    ];
}
