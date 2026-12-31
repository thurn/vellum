// Generated from the card store by `just card header`: notes go below the end marker.
//! Malignus {3}{R}{R}
//! Creature — Elemental Spirit, */*
//!
//! Malignus's power and toughness are each equal to half the highest life total among your
//! opponents, rounded up.
//! Damage that would be dealt by this creature can't be prevented.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Half the highest life total among your opponents, rounded up".
static SIZE: Amount = Amount::Half {
    of: &Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
    round_up: true,
};

pub static CARD: CardDef = Printed::Malignus
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&SIZE, &SIZE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamageBy {
                combat_only: false,
                source: Filter::OneOf(&Objects::This),
            },
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MALIGNUS: &str = Card::Malignus;

    pub const SCENARIOS: &[Scenario] = &[
        // Its controller's 40 life is not counted, and the size is defined in every zone
        // (CR 604.3).
        Scenario::new("Malignus is half an opponent's life, rounded up")
            .life(P0, 40)
            .life(P1, 13)
            .battlefield(P0, &[MALIGNUS])
            .hand(P0, &[MALIGNUS])
            .actions(&[ME.pt(MALIGNUS, 7, 7), ME.pt_in(Zone::Hand, MALIGNUS, 7, 7)]),
        Scenario::new("Malignus's damage kills a blocker with protection from red")
            .interaction(&[Card::VedalkenOutlander])
            .battlefield(P0, &[MALIGNUS])
            .battlefield(P1, &[Card::VedalkenOutlander])
            .actions(&[
                advance_to(1, TurnStep::DeclareAttackers),
                ME.attacks_with(MALIGNUS),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Card::VedalkenOutlander),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Card::VedalkenOutlander, 1),
                THEM.life(20),
            ]),
    ];
}
