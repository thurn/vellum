// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Whispers {2}{B}{B}
//! Enchantment
//!
//! Each creature has "When this creature dies, choose target opponent. That player puts this card
//! from its owner's graveyard onto the battlefield under their control at the beginning of the next
//! end step."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessWhispers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        // "That player puts this card ...": they perform the instruction, not the controller of
        // the delayed ability, which matters to what asks who put a permanent there.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &for_each_player(
                Players::ThatPlayer,
                &put_onto_battlefield(&onto_battlefield_under(
                    carried_object(),
                    Players::ThatPlayer,
                )),
            ),
        ),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&delay_with_player(
            1,
            Objects::TriggeredOnIn(Zone::Graveyard),
            target_player(),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WHISPERS: &str = Card::EndlessWhispers;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // The Bears die in the opponent's turn and return at that turn's end step. The script
        // would stop at the attack if the Bears counted for anyone but the opponent.
        Scenario::new("The targeted opponent is the one who puts the card onto the battlefield")
            .interaction(&[Card::Arboria, Card::Shock])
            .battlefield(P0, &[WHISPERS, Card::Arboria, Card::Mountain, BEARS, GIANT])
            .hand(P0, &[Card::Shock])
            .library(P0, &[Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Mountain, Card::Mountain])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                ME.casts(Card::Shock),
                ME.targets(BEARS),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                THEM.controls(BEARS, 1),
                ME.passes(),
                ME.attacks_with(GIANT),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(3, TurnStep::End),
                THEM.life(17),
            ]),
        Scenario::new("A creature returned to hand did not die")
            .interaction(&[Card::Unsummon])
            .battlefield(P0, &[WHISPERS, Card::Island, BEARS])
            .hand(P0, &[Card::Unsummon])
            .actions(&[
                ME.casts(Card::Unsummon),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                stack(0),
            ]),
    ];
}
