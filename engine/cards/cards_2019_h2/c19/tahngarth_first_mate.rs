// Generated from the card store by `just card header`: notes go below the end marker.
//! Tahngarth, First Mate {2}{R}{G}
//! Legendary Creature — Minotaur Warrior, 5/5
//!
//! Tahngarth can't be blocked by more than one creature.
//! Whenever an opponent attacks with one or more creatures, if Tahngarth is tapped, you may have
//! that opponent gain control of Tahngarth until end of combat. If you do, choose a player or
//! planeswalker that opponent is attacking. Tahngarth is attacking that player or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TahngarthFirstMate
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
        Ability::triggered(&Trigger::attack_with(
            Players::EachOpponent,
            creature(),
            Declared::at_least(1),
        ))
        .only_if(&Condition::Is(this(), Filter::Tapped))
        .effect(&sequence(&[
            may(
                you(),
                &modify(
                    this(),
                    &[Modification::ControlBy(&that_player())],
                    Duration::EndOfCombat,
                ),
            ),
            if_then(
                Condition::Did,
                &Effect::Keyword(&KeywordEffect::Combat(CombatEffect::BecomeAttacking {
                    objects: this(),
                    with: that_player(),
                })),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAHNGARTH: &str = Card::TahngarthFirstMate;
    const TAPPED: &[Permanent] = &[Permanent::new(TAHNGARTH).tapped()];

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent attacks nobody else, so there is nothing to choose.
        Scenario::new("Tahngarth joins an opponent's attack and goes back after combat")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, TAPPED)
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                Resolve,
                ME.yes(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(13),
                ME.controls(TAHNGARTH, 1),
            ]),
        Scenario::new("Tahngarth stays when you decline")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, TAPPED)
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::No),
                ME.controls(TAHNGARTH, 1),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
        Scenario::new("An untapped Tahngarth does not trigger")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TAHNGARTH])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[THEM.attacks_with(Prop::Vanilla), stack(0)]),
    ];
}
