// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Angel {X}{W}
//! Instant
//!
//! Prevent the next X damage that would be dealt to any target this turn. Until end of turn, you
//! may pay {1} any time you could cast an instant. If you do, prevent the next 1 damage that would
//! be dealt to that permanent or player this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GuardianAngel
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                prevent_damage(
                    Recipients::target(SpecIx::new(0)),
                    Prevention::NextAmount(&Amount::X),
                    None,
                    PreventSide::To,
                    false,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::paid_action(mana("{1}"), Duration::EndOfTurn))
            .effect(&prevent_next_damage(carried_target(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGEL: &str = Card::GuardianAngel;
    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Guardian Angel prevents X damage and 1 more for each payment")
            .interaction(&[BOLT])
            .hand(P0, &[ANGEL])
            .battlefield(P0, &[Card::Plains; 4])
            .hand(P1, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(ANGEL),
                ME.x(1),
                ME.targets_player(ME),
                Resolve,
                ME.pays_again(ANGEL),
                ME.pays_again(ANGEL),
                ME.tapped(Card::Plains, 4),
                stack(0),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(20),
            ]),
        Scenario::new("Guardian Angel cast for no X still protects a creature by its payments")
            .interaction(&[BOLT])
            .hand(P0, &[ANGEL])
            .battlefield(P0, &[BEARS, Card::Plains, Card::Plains, Card::Plains])
            .hand(P1, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(ANGEL),
                ME.x(0),
                ME.targets(BEARS),
                Resolve,
                ME.pays_again(ANGEL),
                ME.pays_again(ANGEL),
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                ME.controls(BEARS, 1),
                ME.life(20),
            ]),
        Scenario::new("Guardian Angel offers its payment while a spell would deal the damage")
            .interaction(&[BOLT])
            .hand(P0, &[ANGEL])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P1, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(ANGEL),
                ME.x(0),
                ME.targets_player(ME),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
