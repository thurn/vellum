// Generated from the card store by `just card header`: notes go below the end marker.
//! Fight or Flight {3}{W}
//! Enchantment
//!
//! At the beginning of combat on each opponent's turn, separate all creatures that player controls
//! into two piles. Only creatures in the pile of their choice can attack this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FightOrFlight
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachOpponent,
    ))
    .effect(&sequence(&[
        separate_permanents_for(
            Players::ThatPlayer,
            creature(),
            Some(vellum_card::prompt::PileConsequence::Attack),
        ),
        change_rule(
            &RuleChange {
                players: Players::ThatPlayer,
                what: Governed::OnlyTheseAttack(those()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The player takes the first pile, of the creatures picked, or the second, of the rest.
    const fn takes(player: Player, pile: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n: pile })
    }

    const SEPARATED: Scenario = Scenario::new("separated")
        .battlefield(P0, &[Prop::Vanilla, Prop::GreenWhiteCreature])
        .battlefield(P1, &[Card::FightOrFlight]);

    pub const SCENARIOS: &[Scenario] = &[
        SEPARATED
            .titled("Only creatures in the pile their controller chose attack")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.picks_up_to(Prop::GreenWhiteCreature),
                THEM.done_picking(),
                takes(ME, 0),
                ME.attacks_with(Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Prop::GreenWhiteCreature, 1),
                ME.tapped(Prop::Vanilla, 0),
                THEM.life(17),
            ]),
        SEPARATED
            .titled("A creature outside the chosen pile is refused as an attacker")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.picks_up_to(Prop::GreenWhiteCreature),
                THEM.done_picking(),
                takes(ME, 0),
                ME.deciding(DecisionKind::Attacker, 2),
            ]),
        SEPARATED
            .titled("An empty pile stops every attack")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.done_picking(),
                takes(ME, 0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        SEPARATED
            .titled("A land that becomes a creature after the piles were made can't attack")
            .interaction(&[Card::MishrasFactory])
            .battlefield(P0, &[Prop::Vanilla, Card::MishrasFactory, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.picks_up_to(Prop::Vanilla),
                takes(ME, 0),
                ME.activates(Card::MishrasFactory, 1),
                Resolve,
                ME.creature(Card::MishrasFactory, true),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Card::MishrasFactory, 0),
            ]),
        SEPARATED
            .titled("With two, only creatures in both chosen piles attack")
            .battlefield(
                P0,
                &[Prop::Vanilla, Prop::GreenWhiteCreature, Prop::GreenCreature],
            )
            .battlefield(P1, &[Card::FightOrFlight, Card::FightOrFlight])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.picks_up_to(Prop::GreenWhiteCreature),
                THEM.picks_up_to(Prop::GreenCreature),
                THEM.done_picking(),
                takes(ME, 0),
                Resolve,
                THEM.picks_up_to(Prop::GreenCreature),
                THEM.done_picking(),
                takes(ME, 1),
                ME.attacks_with(Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Prop::GreenWhiteCreature, 1),
                ME.tapped(Prop::GreenCreature, 0),
                ME.tapped(Prop::Vanilla, 0),
            ]),
    ];
}
