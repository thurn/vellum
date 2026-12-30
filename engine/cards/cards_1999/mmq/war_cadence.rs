// Generated from the card store by `just card header`: notes go below the end marker.
//! War Cadence {2}{R}
//! Enchantment
//!
//! {X}{R}: This turn, creatures can't block unless their controller pays {X} for each blocking
//! creature they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarCadence
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{R}"))).effect(&change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::BlockCostBy(&Amount::X),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CADENCE: &str = Card::WarCadence;
    const RED: &str = Card::Mountain;

    /// One activation with this X, resolved.
    const fn cadence(x: u8) -> [Action; 3] {
        [ME.activates(CADENCE, 0), ME.x(x), Resolve]
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Both lands pay for the one blocker.
        Scenario::new("a creature blocks past War Cadence for {X}")
            .battlefield(P0, &[CADENCE, RED, RED, RED, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature, Card::Forest, Card::Forest])
            .actions(&[
                cadence(2)[0],
                cadence(2)[1],
                cadence(2)[2],
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.tapped(Card::Forest, 2),
            ]),
        // Two activations of 1 and 1 add up to {2}, which one land doesn't pay.
        Scenario::new("two activations of War Cadence add up")
            .battlefield(P0, &[CADENCE, RED, RED, RED, RED, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature, Card::Forest])
            .actions(&[
                cadence(1)[0],
                cadence(1)[1],
                cadence(1)[2],
                cadence(1)[0],
                cadence(1)[1],
                cadence(1)[2],
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                THEM.tapped(Card::Forest, 0),
            ]),
        // 2004-10-04: "You can choose X=0. This doesn't have an effect most of the time".
        Scenario::new("War Cadence with an X of 0 taxes no blocker")
            .battlefield(P0, &[CADENCE, RED, RED, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                cadence(0)[0],
                cadence(0)[1],
                cadence(0)[2],
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        // The Assassin arrives after the ability resolved, and its controller has no mana left.
        Scenario::new("War Cadence taxes a creature that enters later in the turn")
            .battlefield(P0, &[CADENCE, RED, RED, Prop::Vanilla])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Prop::FlashCreature])
            .actions(&[
                cadence(1)[0],
                cadence(1)[1],
                cadence(1)[2],
                ME.passes(),
                THEM.casts(Prop::FlashCreature),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
