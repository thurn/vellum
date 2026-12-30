// Generated from the card store by `just card header`: notes go below the end marker.
//! Geode Rager {4}{R}{R}
//! Creature — Elemental, 4/3
//!
//! First strike
//! Landfall — Whenever a land you control enters, goad each creature target player controls. (Until
//! your next turn, those creatures attack each combat if able and attack a player other than you if
//! able.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOURS_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GeodeRager
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&LAND_YOURS_ENTERS)
        .landfall()
        .target(&TargetSpec::player())
        .effect(&goad(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::CREATURE),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAGER: &str = Card::GeodeRager;

    pub const SCENARIOS: &[Scenario] = &[
        // The target player's creature has to attack; its controller's opponent's creatures
        // don't.
        Scenario::new("Geode Rager goads the target player's creatures and no others")
            .battlefield(P0, &[RAGER, Prop::GreenCreature])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::Mountain])
            .actions(&[
                ME.plays(Card::Mountain),
                ME.targets_player(THEM),
                Resolve,
                // Its controller's creatures may still hold back.
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                advance_to(2, TurnStep::DeclareAttackers),
                Player(P1).attacking(Prop::Vanilla, 1),
            ]),
    ];
}
