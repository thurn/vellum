// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Turret {2}{R}
//! Artifact
//!
//! At the beginning of combat on your turn, up to one target creature gets +2/+0 and gains
//! firebending 2 until end of turn.
//! {R}: Put a charge counter on this artifact.
//! Remove fifty charge counters from this artifact: It deals 50 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireNationTurret
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0), Modification::grant(0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::remove_n(CounterKind::Charge, 50)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(50)),
    ])
    .grants(&[firebending(2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TURRET: &str = Card::FireNationTurret;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("beginning of combat gives +2/+0 and firebending 2")
            .battlefield(P0, &[TURRET, BEAR])
            .actions(&[
                ME.target_count(1),
                Resolve,
                ME.pt(BEAR, 4, 2),
                ME.passes(),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 2),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.mana(ManaColor::Red, 2),
                advance_to(1, TurnStep::PostcombatMain),
                ME.mana(ManaColor::Red, 0),
            ]),
        Scenario::new("two turrets stack firebending grants on one creature")
            .battlefield(P0, &[TURRET, TURRET, BEAR])
            .actions(&[
                ME.target_count(1),
                ME.target_count(1),
                Resolve,
                Resolve,
                ME.pt(BEAR, 6, 2),
                ME.passes(),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                Resolve,
                ME.mana(ManaColor::Red, 4),
            ]),
        Scenario::new("granted firebending survives a vanished turret")
            .battlefield(P0, &[TURRET, BEAR])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                THEM.passes(),
                ME.target_count(1),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(TURRET),
                ME.controls(TURRET, 0),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 2),
            ]),
        Scenario::new("charge ability adds a counter")
            .battlefield(P0, &[TURRET, Card::Mountain])
            .actions(&[
                ME.activates(TURRET, 1),
                Resolve,
                ME.counters(TURRET, CounterKind::Charge, 1),
            ]),
        Scenario::new("forty-nine charge counters cannot activate the fifty-counter ability")
            .permanents(
                P0,
                &[
                    Permanent::new(TURRET).counters(CounterKind::Charge, 49),
                    Permanent::new(Card::Mountain),
                ],
            )
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.activates(TURRET, 1),
                Resolve,
                ME.counters(TURRET, CounterKind::Charge, 50),
                ME.activates(TURRET, 2),
                ME.targets_player(THEM),
                Resolve,
                wins(ME),
            ]),
        Scenario::new("fifty charge counters deal 50 damage to an opponent")
            .permanents(
                P0,
                &[Permanent::new(TURRET).counters(CounterKind::Charge, 50)],
            )
            .actions(&[
                ME.activates(TURRET, 2),
                ME.targets_player(THEM),
                Resolve,
                wins(ME),
            ]),
    ];
}
