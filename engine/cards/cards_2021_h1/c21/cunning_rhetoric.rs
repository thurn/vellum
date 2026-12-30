// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Rhetoric {2}{B}
//! Enchantment
//!
//! Whenever an opponent attacks you and/or one or more planeswalkers you control, exile the top
//! card of that player's library. You may play that card for as long as it remains exiled, and you
//! may spend mana as though it were mana of any color to cast it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_YOU_OR_YOURS: Trigger = Trigger::attack_with(
    Players::EachOpponent,
    Filter::AttackingYouOrYourPlaneswalkers,
    Declared::ANY,
);

pub static CARD: CardDef = Printed::CunningRhetoric
    .abilities(&[
        Ability::triggered(&ATTACKS_YOU_OR_YOURS).effect(&sequence(&[
            exile(top_of_library(&Players::ThatPlayer, 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RHETORIC: &str = Card::CunningRhetoric;

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    /// P0 has the enchantment, and P1 attacks on turn 2 after drawing an Island.
    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .battlefield(P0, &[RHETORIC])
        .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Forest, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("Attacking you exiles one card of the attacker's library that you may play")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(Prop::Vanilla),
                attacks(Player(P1), Player(P0)),
                Player(P1).attacks_with(Prop::Flier),
                attacks(Player(P1), Player(P0)),
                Resolve,
                Player(P1).has(Zone::Exile, Card::Forest, 1),
                Player(P1).has_cards(Zone::Exile, 1),
                advance_to(4, TurnStep::PrecombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
        POD.titled("An attack on another opponent exiles nothing")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(Prop::Vanilla),
                attacks(Player(P1), Player(P2)),
                Player(P1).attacks_with(Prop::Flier),
                attacks(Player(P1), Player(P2)),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P1).has_cards(Zone::Exile, 0),
            ]),
    ];
}
