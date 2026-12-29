// Generated from the card store by `just card header`: notes go below the end marker.
//! Will of the Mardu {2}{W}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Create a number of 1/1 red Warrior creature tokens equal to the number of creatures target
//! player controls.
//! • Will of the Mardu deals damage to target creature equal to the number of creatures you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

const CONTROLS_COMMANDER: Condition =
    exists(&permanents(Filter::All(&[yours(), Filter::Commander])));

pub static CARD: CardDef = Printed::WillOfTheMardu
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &create_tokens_arriving(
                    you(),
                    &WARRIOR,
                    Amount::Count(&permanents_controlled_by(&target_player(), creature())),
                    Arrival::NONE,
                ),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Count(&permanents(creature_you_control())),
                },
                &[TargetSpec::creature()],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: CONTROLS_COMMANDER,
            max: 2,
            optional: true,
        }),
    )])
    .wordings(&[Wording::of(0).says_number_of()])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILL: &str = Card::WillOfTheMardu;
    const COMMANDER: &str = Prop::Vanilla;
    const BOLT: &str = Card::LightningBolt;
    const WARRIOR: &str = "Warrior Token";

    const fn mode(player: Player, index: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n: index })
    }

    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[])
        .commander(P0, COMMANDER)
        .command_zone(P1, &[Prop::Flier])
        .command_zone(P2, &[Prop::GreenCreature])
        .library(P0, &[Card::Plains; 6])
        .library(P1, &[Card::Mountain; 6])
        .library(P2, &[Card::Forest; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("Will of the Mardu counts newly created Warriors for its damage mode")
            .battlefield(P0, &[COMMANDER, Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::GreenWhiteCreature, Prop::GreenCreature])
            .hand(P0, &[WILL])
            .actions(&[
                ME.casts(WILL),
                mode(ME, 0),
                mode(ME, 1),
                ME.targets_player(THEM),
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                // Mode 1 creates 2 Warriors (3 creatures total with COMMANDER); Mode 2 deals 3
                // damage, killing the 3/3.
                ME.controls(WARRIOR, 2),
                THEM.controls(Prop::GreenWhiteCreature, 0),
            ]),
        POD.titled("Will of the Mardu still creates tokens when the damage target becomes illegal")
            .interaction(&[BOLT])
            .battlefield(P0, &[COMMANDER, Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature, Card::Mountain])
            .hand(P0, &[WILL])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(WILL),
                mode(ME, 0),
                mode(ME, 1),
                ME.targets_player(THEM),
                ME.targets(Prop::Flier),
                // P1 kills the targeted Flier in response; Mode 2's target is illegal, Mode 1 still
                // resolves and creates 1 Warrior for P1's remaining creature.
                THEM.casts(BOLT),
                THEM.targets(Prop::Flier),
                Resolve,
                THEM.controls(Prop::Flier, 0),
                ME.controls(WARRIOR, 1),
            ]),
    ];
}
