// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionist's Gambit {2}{U}{U}
//! Instant
//!
//! Cast this spell only during the declare blockers step on an opponent's turn.
//! Remove all attacking creatures from combat and untap them. After this phase, there is an
//! additional combat phase. Each of those creatures attacks that combat if able. They can't attack
//! you or planeswalkers you control that combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

const ALL_ATTACKERS: Objects = permanents(Filter::All(&[creature(), Filter::Attacking]));

/// "Each of those creatures attacks that combat if able."
static ATTACK_THAT_COMBAT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(Objects::Those),
    when: When::AsUsual,
};

/// "They can't attack you or planeswalkers you control that combat."
static CANT_ATTACK_YOU: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackYouOrYourPlaneswalkers(Objects::Those),
    when: When::Never,
};

pub static CARD: CardDef = Printed::IllusionistsGambit
    .cast_only_if(&Condition::During {
        turn: Some(Players::EachOpponent),
        point: TurnPoint::Step(TurnStep::DeclareBlockers),
    })
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
            ALL_ATTACKERS,
        ))),
        Effect::Untap(those()),
        Effect::Turn(TurnEffect::AdditionalPhases {
            after: TurnPhase::Combat,
            phases: &[TurnPhase::Combat],
            only: None,
        }),
        change_rule(&ATTACK_THAT_COMBAT, Duration::ThatCombat),
        change_rule(&CANT_ATTACK_YOU, Duration::ThatCombat),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAMBIT: &str = Card::IllusionistsGambit;

    pub const SCENARIOS: &[Scenario] = &[
        // With no other player to attack, the creatures may not attack in the added combat, though
        // they must if able.
        Scenario::new("the attackers untap and can't attack their only opponent again")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P1, &[Card::Forest])
            .hand(P0, &[GAMBIT])
            .battlefield(P0, &[Card::Island; 4])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::DeclareBlockers),
                THEM.passes(),
                // Nobody can respond, so it resolves, and nothing is asked until the main phase after
                // the added combat, in which the land can be played.
                ME.casts(GAMBIT),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.attacking(Prop::Vanilla, 0),
                THEM.tapped(Prop::Vanilla, 0),
                ME.life(20),
            ]),
    ];
}
