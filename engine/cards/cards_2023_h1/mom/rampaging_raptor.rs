// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Raptor {2}{R}{R}
//! Creature — Dinosaur, 4/4
//!
//! Trample, haste
//! {2}{R}: This creature gets +2/+0 until end of turn.
//! Whenever this creature deals combat damage to an opponent, it deals that much damage to target
//! planeswalker that player controls or battle that player protects.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingRaptor
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent))
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::ThatPlayer),
                ]),
                Filter::All(&[
                    Filter::Types(Types::BATTLE),
                    Filter::ProtectedBy(&Players::ThatPlayer),
                ]),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAPTOR: &str = Card::RampagingRaptor;
    const SIEGE: &str = Card::InvasionOfErgamon;

    pub const SCENARIOS: &[Scenario] = &[
        // The targets are the planeswalker they control and the Siege they protect, not the
        // planeswalker the Raptor's controller has.
        Scenario::new("the battle that player protects is dealt that much damage")
            .interaction(&[SIEGE])
            .battlefield(P0, &[RAPTOR, Prop::Planeswalker])
            .permanents(P0, &[Permanent::new(SIEGE)])
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RAPTOR),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(SIEGE),
                Resolve,
                THEM.life(16),
                ME.counters(SIEGE, CounterKind::Defense, 1),
            ]),
    ];
}
