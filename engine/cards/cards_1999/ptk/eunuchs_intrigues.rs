// Generated from the card store by `just card header`: notes go below the end marker.
//! Eunuchs' Intrigues {2}{R}
//! Sorcery
//!
//! Target opponent chooses a creature they control. Other creatures they control can't block this
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creatures they control can't block this turn."
static OTHERS_CANT_BLOCK: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::Block(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&those())),
        Filter::Whose(&Players::You),
    ]))),
    when: When::Never,
};

pub static CARD: CardDef = Printed::EunuchsIntrigues
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                permanents_controlled_by(&target_player(), creature()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            change_rule(&OTHERS_CANT_BLOCK, Duration::EndOfTurn),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INTRIGUES: &str = Card::EunuchsIntrigues;
    const SPARED: &str = Prop::GreenCreature;
    const OTHER: &str = Prop::Vanilla;
    const ATTACKER: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The chosen creature can still block after Eunuchs' Intrigues")
            .hand(P0, &[INTRIGUES])
            .battlefield(
                P0,
                &[ATTACKER, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .battlefield(P1, &[SPARED, OTHER])
            .actions(&[
                ME.casts(INTRIGUES),
                Resolve,
                THEM.picks(SPARED),
                ME.attacks_with(ATTACKER),
                THEM.chooses(DecisionKind::Blocker, SPARED),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("Creatures not chosen can't block after Eunuchs' Intrigues")
            .hand(P0, &[INTRIGUES])
            .battlefield(
                P0,
                &[ATTACKER, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .permanents(
                P1,
                &[Permanent::new(SPARED).tapped(), Permanent::new(OTHER)],
            )
            .actions(&[
                ME.casts(INTRIGUES),
                Resolve,
                THEM.picks(SPARED),
                ME.attacks_with(ATTACKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
