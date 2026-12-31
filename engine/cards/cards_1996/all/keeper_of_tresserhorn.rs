// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of Tresserhorn {5}{B}
//! Creature — Avatar, 6/6
//!
//! Whenever this creature attacks and isn't blocked, it assigns no combat damage this turn and
//! defending player loses 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfTresserhorn
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            change_rule(
                &assigns_combat_damage(Objects::This, Assigns::Nothing),
                Duration::EndOfTurn,
            ),
            lose_life(defending_player(), 2),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KEEPER: &str = Card::KeeperOfTresserhorn;

    pub const SCENARIOS: &[Scenario] = &[
        // The first ability resolves while the second waits, so for a moment only one of the two
        // assigns no combat damage. The other attacker deals its 2.
        Scenario::new("two unblocked Keepers of Tresserhorn cost 2 life each beside a strike")
            .battlefield(P0, &[KEEPER, KEEPER, Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KEEPER),
                ME.attacks_with(KEEPER),
                ME.attacks_with(Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(2),
                Resolve,
                THEM.life(18),
                Resolve,
                THEM.life(16),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(14),
            ]),
        // Only the unblocked one assigns no combat damage. The instant in hand stops its player in
        // the second main phase, where inspecting the two Keepers still tells them apart.
        Scenario::new("one Keeper of Tresserhorn is blocked and the other is not")
            .battlefield(
                P0,
                &[KEEPER, KEEPER, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Prop::Removal])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KEEPER),
                ME.attacks_with(KEEPER),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                THEM.life(18),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
        // CR 509.1h: a creature remains blocked even if its blocker is removed from combat.
        Scenario::new("a Keeper of Tresserhorn whose blocker leaves stays blocked")
            .battlefield(P0, &[KEEPER, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Prop::Removal])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KEEPER),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
                ME.casts(Prop::Removal),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
    ];
}
