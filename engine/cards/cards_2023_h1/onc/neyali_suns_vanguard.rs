// Generated from the card store by `just card header`: notes go below the end marker.
//! Neyali, Suns' Vanguard {2}{R}{W}
//! Legendary Creature — Human Rebel, 3/3
//!
//! Attacking tokens you control have double strike.
//! Whenever one or more tokens you control attack a player, exile the top card of your library.
//! During any turn you attacked with a token, you may play that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Declared;

/// "Attacking tokens you control".
const ATTACKING_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Token,
    Filter::Attacking,
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::NeyaliSunsVanguard
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: ATTACKING_TOKENS,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::triggered(
            &const { Trigger::attack_with(Players::You, Filter::Token, Declared::ANY.at_player()) },
        )
        .effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN
                    .played()
                    .only_if(&Condition::AttackedWith(Players::You, &Filter::Token)),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REBEL: &str = "Rebel Token";

    const fn at(defender: Player) -> Action {
        ME.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("tokens attacking two players exile a card for each")
                .seats(3)
                .interaction(&[Card::HexgoldHoverwings])
                .battlefield(P0, &[Card::NeyaliSunsVanguard])
                .permanents(P0, &[Permanent::token(REBEL), Permanent::token(REBEL)])
                .library(P0, &[Card::Island, Card::Island, Card::HexgoldHoverwings])
                .actions(&[
                    ME.attacks_with(REBEL),
                    at(THEM),
                    ME.attacks_with(REBEL),
                    at(Player(P2)),
                ME.done_attacking(),
                    Resolve,
                    Resolve,
                    ME.has_cards(Zone::Exile, 2),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                    Player(P2).life(16),
                ]),
        ];
}
