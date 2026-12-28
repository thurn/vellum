// Generated from the card store by `just card header`: notes go below the end marker.
//! Grilka, Widowed Warrior {5}{R}
//! Legendary Creature — Klingon Warrior, 5/5
//!
//! When Grilka enters, gain control of target creature an opponent controls until end of turn.
//! Untap it. Until end of turn, it gains trample, haste, and "Whenever this creature deals combat
//! damage to a player, create that many tapped Treasure tokens."
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GrilkaWidowedWarrior
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::Name),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &TREASURE, Amount::Carried, Arrival::TAPPED),
        ),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The stolen creature deals 2 damage, so it makes two Treasures.
        Scenario::new("the taken creature makes Treasures")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears])
            .hand(P0, &[Card::GrilkaWidowedWarrior])
            .actions(&[
                ME.casts(Card::GrilkaWidowedWarrior),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GrizzlyBears),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(Token::TreasureToken.name, 2),
                THEM.life(18),
            ]),
    ];
}
