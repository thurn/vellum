// Generated from the card store by `just card header`: notes go below the end marker.
//! Bond of Passion {4}{R}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. Bond of Passion deals 2 damage to any other target.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BondOfPassion
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::any_target().distinct()])
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(2),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOND: &str = Card::BondOfPassion;
    const CREATURE: &str = Prop::GreenCreature;
    const MOUNTAINS: &[&str] = &[Card::Mountain; 6];

    pub const SCENARIOS: &[Scenario] = &[
        // The stolen creature untaps and attacks with haste, and goes back to its owner as the
        // turn ends.
        Scenario::new("Bond of Passion's creature attacks and goes back at end of turn")
            .hand(P0, &[BOND])
            .battlefield(P0, MOUNTAINS)
            .permanents(P1, &[Permanent::new(CREATURE).tapped()])
            .library(P0, &[Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Mountain, Card::Mountain])
            .actions(&[
                // The only creature is the first target, chosen without asking.
                ME.casts(BOND),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(CREATURE, 1),
                ME.tapped(CREATURE, 0),
                THEM.life(18),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // The only attacker is declared, and nothing else is asked until the
                // opponent's turn.
                ME.attacks_with(CREATURE),
                THEM.life(16),
                THEM.controls(CREATURE, 1),
            ]),
        // Haste lasts only for the turn: Mother of Runes, cast this turn, can use its {T}
        // ability after Bond of Passion, and can't in the opponent's upkeep, as it still hasn't
        // been under its controller's control since their most recent turn began. The instant
        // in hand gets its controller priority in that upkeep.
        Scenario::new("Bond of Passion's haste ends with the turn")
            .interaction(&[Card::MotherOfRunes])
            .hand(P0, &[BOND, Prop::Removal, Card::MotherOfRunes])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Mountain, Card::Mountain])
            .actions(&[
                ME.casts(Card::MotherOfRunes),
                Resolve,
                ME.can_activate(Card::MotherOfRunes, false),
                ME.casts(BOND),
                ME.targets(Card::MotherOfRunes),
                ME.targets_player(THEM),
                Resolve,
                ME.can_activate(Card::MotherOfRunes, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.can_activate(Card::MotherOfRunes, false),
            ]),
        // The ruling: "If either target becomes illegal after Bond of Passion is cast but before
        // it resolves, the other is still affected as appropriate." The opponent returns the
        // creature to its owner's hand in response, and the 2 damage is still dealt.
        Scenario::new("Bond of Passion still deals its damage when its creature is gone")
            .hand(P0, &[BOND])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    CREATURE,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(BOND),
                ME.targets_player(THEM),
                THEM.casts(Prop::Removal),
                THEM.targets(CREATURE),
                // The return, then Bond of Passion, whose only legal target is the player.
                Resolve,
                ME.has(Zone::Hand, CREATURE, 1),
                THEM.life(18),
            ]),
    ];
}
