// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Shallow Graves {2}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a player attacks enchanted player with one or more creatures, that attacking player may
//! create a tapped 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Curse of Shallow Graves
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::CurseOfShallowGraves
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked()).effect(&may(
            ATTACKING_PLAYER,
            &create_tapped_tokens(ATTACKING_PLAYER, &ZOMBIE, 1),
        )),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfShallowGraves;
    const ZOMBIE: &str = "Zombie Token";

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[CURSE])
        .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
        .library(P0, &[Card::Swamp; 2])
        .library(P1, &[Card::Swamp; 2]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("Attacking the enchanted player with two creatures makes one tapped Zombie")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                    Prop::Flier,
                ],
            )
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::Flier),
                Resolve,
                ME.yes(),
                stack(0),
                ME.controls(ZOMBIE, 1),
                ME.tapped(ZOMBIE, 1),
                THEM.controls(ZOMBIE, 0),
            ]),
        SETUP
            .titled("The player attacking you may decline the Zombie")
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                Resolve,
                THEM.no(),
                stack(0),
                THEM.controls(ZOMBIE, 0),
                ME.controls(ZOMBIE, 0),
            ]),
        SETUP
            .titled("The player attacking you gets the Zombie, not the Curse's controller")
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                Resolve,
                THEM.yes(),
                THEM.controls(ZOMBIE, 1),
                THEM.tapped(ZOMBIE, 1),
                ME.controls(ZOMBIE, 0),
            ]),
        SETUP
            .titled("An attack on only the enchanted player's planeswalker makes no Zombie")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Prop::Vanilla])
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ZOMBIE, 0),
                THEM.controls(ZOMBIE, 0),
            ]),
    ];
}
