// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior's Blades {2}{R}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, it deals 3 damage to any target and you gain 3 life.
//! Equipped creature gets +2/+1.
//! Equip {3}. This ability costs {1} less to activate for each +1/+1 counter on the creature it
//! targets.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorsBlades
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                gain_life(you(), 3),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{3}"))
            .costs_less_by(&Amount::Counters(target(), CounterKind::PlusOne)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADES: &str = Card::WarriorsBlades;
    const MOUNTAIN: &str = Card::Mountain;
    const COUNTERED: &str = Prop::Vanilla;
    const PLAIN: &str = Prop::GreenCreature;

    /// P0 has Warrior's Blades, four Mountains, a creature with two +1/+1 counters and one with
    /// none.
    const READY: Scenario = Scenario::new("ready")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[BLADES, PLAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(
            P0,
            &[Permanent::new(COUNTERED).counters(CounterKind::PlusOne, 2)],
        );

    pub const SCENARIOS: &[Scenario] = &[
        READY
            .titled("equipping a creature with two +1/+1 counters costs {2} less")
            .actions(&[
                ME.activates(BLADES, 2),
                ME.targets(COUNTERED),
                ME.tapped(MOUNTAIN, 1),
                Resolve,
                ME.pt(COUNTERED, 6, 4),
            ]),
        READY
            .titled("equipping a creature with no +1/+1 counter costs {3}")
            .actions(&[
                ME.activates(BLADES, 2),
                ME.targets(PLAIN),
                ME.tapped(MOUNTAIN, 3),
            ]),
    ];
}
