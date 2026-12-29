// Generated from the card store by `just card header`: notes go below the end marker.
//! Derevi, Empyrial Tactician {G}{W}{U}
//! Legendary Creature — Bird Wizard, 2/3
//!
//! Flying
//! When Derevi enters and whenever a creature you control deals combat damage to a player, you may
//! tap or untap target permanent.
//! {1}{G}{W}{U}: Put Derevi onto the battlefield from the command zone.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const COMBAT_DAMAGE: Trigger = Trigger::deals_damage(
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Dealing::Combat,
    DealtTo::Player,
);
const ENTERS_OR_COMBAT_DAMAGE: Trigger = Trigger::ENTERS.also(&COMBAT_DAMAGE);

static FROM_COMMAND: PutOnto = onto_battlefield(this());

pub static CARD: CardDef = Printed::DereviEmpyrialTactician
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&ENTERS_OR_COMBAT_DAMAGE)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
        Ability::activated(Cost::mana(mana("{1}{G}{W}{U}")))
            .in_zones(ZoneSet::of(Zone::Command))
            .effect(&put_onto_battlefield(&FROM_COMMAND)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEREVI: &str = Card::DereviEmpyrialTactician;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Derevi enters from the command zone without being cast")
                .format(GameFormat::Commander)
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Plains,
                        Card::Island,
                        Card::Island,
                        Prop::Vanilla,
                    ],
                )
                .command_zone(P0, &[DEREVI])
                .command_zone(P1, &[DEREVI])
                .actions(&[
                    ME.activates(DEREVI, 1),
                    Resolve,
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.yes(),
                    ME.controls(DEREVI, 1),
                    ME.tapped(Prop::Vanilla, 1),
                ]),
        ];
}
