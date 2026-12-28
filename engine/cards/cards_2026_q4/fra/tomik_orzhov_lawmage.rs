// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomik, Orzhov Lawmage {1}{W}
//! Legendary Creature — Human Advisor, 2/1
//!
//! Flying
//! Planeswalkers you control have "No more than one creature can attack this planeswalker each
//! combat."
//! {T}: Target creature with a +1/+1 counter on it gains flying until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomikOrzhovLawmage
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: this(),
            rule: PermanentRule::AttackedByAtMost(1),
        },
        when: When::AsUsual,
    })])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOMIK: &str = Card::TomikOrzhovLawmage;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only one creature can attack Tomik's controller's planeswalker")
                .battlefield(P0, &[Prop::Vanilla, Prop::Flier])
                .battlefield(P1, &[TOMIK, Prop::Planeswalker])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                    // The second attacker is asked nothing: only the player is left to attack.
                    ME.attacks_with(Prop::Flier),
                    THEM.answers(DecisionKind::Blocker, Pick::Done),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(17),
                ]),
        ];
}
