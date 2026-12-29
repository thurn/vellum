// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar Roku, Firebender {3}{R}{R}{R}
//! Legendary Creature — Human Avatar, 6/6
//!
//! Whenever a player attacks, add six {R}. Until end of combat, you don't lose this mana as steps
//! end.
//! {R}{R}{R}: Target creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarRokuFirebender
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::EachPlayer))
            .effect(&firebending_mana(Amount::Fixed(6))),
        Ability::activated(Cost::mana(mana("{R}{R}{R}")))
            .target(&TargetSpec::permanent(creature()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROKU: &str = Card::AvatarRokuFirebender;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("your attack adds six red mana kept through combat")
            .battlefield(P0, &[ROKU])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ROKU),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 6),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.mana(ManaColor::Red, 6),
                advance_to(1, TurnStep::PostcombatMain),
                ME.mana(ManaColor::Red, 0),
            ]),
        Scenario::new("opponent attack adds six red mana for Roku's controller")
            .battlefield(P0, &[ROKU])
            .battlefield(P1, &[BEAR])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEAR),
                advance_to(2, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 6),
                THEM.passes(),
                ME.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::DeclareBlockers),
                ME.mana(ManaColor::Red, 6),
                advance_to(2, TurnStep::PostcombatMain),
                ME.mana(ManaColor::Red, 0),
            ]),
        Scenario::new("activated ability gives +3/+0 until end of turn")
            .battlefield(
                P0,
                &[ROKU, BEAR, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .actions(&[
                ME.activates(ROKU, 1),
                ME.targets(ROKU),
                Resolve,
                ME.pt(ROKU, 9, 6),
            ]),
        Scenario::new("two combats each add six red mana and empty between combats")
            .battlefield(P0, &[ROKU])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ROKU),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 6),
                advance_to(1, TurnStep::PostcombatMain),
                ME.mana(ManaColor::Red, 0),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ROKU),
                advance_to(3, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 6),
                advance_to(3, TurnStep::PostcombatMain),
                ME.mana(ManaColor::Red, 0),
            ]),
    ];
}
