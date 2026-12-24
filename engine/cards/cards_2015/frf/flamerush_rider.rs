// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamerush Rider {4}{R}
//! Creature — Human Warrior, 3/3
//!
//! Whenever this creature attacks, create a token that's a copy of another target attacking
//! creature and that's tapped and attacking. Exile the token at end of combat.
//! Dash {2}{R}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.

use crate::prelude::*;

/// "Another target attacking creature".
const ANOTHER_ATTACKER: TargetSpec =
    TargetSpec::permanent(Filter::All(&[creature(), Filter::Attacking])).other();

pub static CARD: CardDef = Printed::FlamerushRider
    .casting(&[CastingOption::Dash(mana("{2}{R}{R}"))])
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&ANOTHER_ATTACKER)
            .effect(&sequence(&[
                create_copies_arriving(
                    you(),
                    target(),
                    Amount::Fixed(1),
                    None,
                    &Arrival::attacking(each_opponent()),
                ),
                delay_with(2, those()),
            ])),
        Ability::dash(),
        // "Exile the token at end of combat."
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIDER: &str = Card::FlamerushRider;
    const ELK: &str = Prop::Vanilla;

    const DASH: Action = Action::Cast {
        player: P0,
        card: RIDER,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // The copy of the 2/1 arrives tapped and attacking, so it deals its 2 beside the
        // Rider's 3 and the Elk's 2, and is exiled at end of combat.
        Scenario::new("Flamerush Rider's copy attacks and is exiled at end of combat")
            .battlefield(P0, &[RIDER, ELK])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RIDER),
                ME.attacks_with(ELK),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.controls(ELK, 2),
                ME.attacking(ELK, 2),
                ME.tapped(ELK, 2),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(13),
                stack(1),
                Resolve,
                ME.controls(ELK, 1),
                ME.controls(RIDER, 1),
            ]),
        // Attacking alone, the Rider has no other attacking creature to target, so its
        // ability is removed from the stack. Cast for its dash cost, it has haste and
        // returns to its owner's hand at the beginning of the end step; the Elk that just
        // arrived has no haste and can't attack.
        Scenario::new("Dashed Flamerush Rider attacks alone and returns to hand")
            .hand(P0, &[RIDER])
            .battlefield(P0, &[Card::Mountain; 4])
            .permanents(P0, &[Permanent::new(ELK).sick()])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                DASH,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 2),
                ME.attacks_with(RIDER),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(17),
                ME.controls(ELK, 1),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, RIDER, 1),
            ]),
    ];
}
