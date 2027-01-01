// Generated from the card store by `just card header`: notes go below the end marker.
//! Delirium {1}{B}{R}
//! Instant
//!
//! Cast this spell only during an opponent's turn.
//! Tap target creature that player controls. That creature deals damage equal to its power to the
//! player. Prevent all combat damage that would be dealt to and dealt by the creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Delirium
    .cast_only_if(&Condition::TurnOf(Players::EachOpponent))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::ACTIVE_OPPONENT,
        ])))
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Players(Players::ControllerOf(target())),
                amount: Amount::Power(target()),
            }),
            prevent_all_combat_damage(target(), PreventSide::ToAndBy),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::The(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DELIRIUM: &str = Card::Delirium;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only a creature of the opponent whose turn it is can be a target")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Swamp, Card::Mountain, Card::Mountain, Prop::Flier],
            )
            .battlefield(P2, &[Prop::GreenCreature])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
            .hand(P0, &[DELIRIUM])
            .actions(&[
                // The only legal target is chosen without a question.
                ME.casts(DELIRIUM),
                THEM.tapped(Prop::Vanilla, 1),
                THEM.life(18),
            ]),
        Scenario::new("The attacker deals no combat damage and is dealt none")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[DELIRIUM])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                // The only legal target is chosen without a question.
                ME.casts(DELIRIUM),
                THEM.life(18),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                ME.controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
