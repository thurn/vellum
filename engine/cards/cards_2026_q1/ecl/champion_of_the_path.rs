// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of the Path {3}{R}
//! Creature — Elemental Sorcerer, 7/3
//!
//! As an additional cost to cast this spell, behold an Elemental and exile it. (Exile an Elemental
//! you control or an Elemental card from your hand.)
//! Whenever another Elemental you control enters, it deals damage equal to its power to each
//! opponent.
//! When this creature leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ChampionOfThePath
    .additional_cost(&[CostPart::behold_and_exile(&Filter::Subtype(
        Subtype::Elemental,
    ))])
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(Filter::All(&[
                Filter::Subtype(Subtype::Elemental),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: Objects::TriggeredOn,
            to: &Recipients::Players(Players::EachOpponent),
            amount: Amount::Power(Objects::TriggeredOn),
        })),
        when_leaves(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PATH: &str = Card::ChampionOfThePath;
    const ELEMENTAL: &str = Card::BallLightning;
    const ELEMENTAL_TOKEN: &str = Token::ElementalToken.name;
    const PYROMANCER: &str = Card::YoungPyromancer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Champion of the Path exiles an Elemental from hand and returns it when leaving",
        )
        .interaction(&[ELEMENTAL, Card::Unsummon])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Island,
            ],
        )
        .hand(P0, &[PATH, ELEMENTAL, Card::Unsummon])
        .actions(&[
            ME.casts(PATH),
            ME.has(Zone::Exile, ELEMENTAL, 1),
            Resolve,
            ME.controls(PATH, 1),
            ME.casts(Card::Unsummon),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, ELEMENTAL, 1),
            ME.has(Zone::Hand, PATH, 1),
        ]),
        Scenario::new("An Elemental token exiled for Champion of the Path never returns")
            .interaction(&[Card::Unsummon, ELEMENTAL_TOKEN, PYROMANCER])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .permanents(
                P0,
                &[
                    Permanent::token(ELEMENTAL_TOKEN),
                    Permanent::token(ELEMENTAL_TOKEN),
                ],
            )
            .hand(P0, &[PATH, Card::Unsummon])
            .graveyard(P1, &[PYROMANCER])
            .actions(&[
                ME.casts(PATH),
                ME.controls(ELEMENTAL_TOKEN, 1),
                Resolve,
                ME.casts(Card::Unsummon),
                ME.targets(PATH),
                Resolve,
                Resolve,
                ME.controls(ELEMENTAL_TOKEN, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new(
            "Another Elemental entering deals damage equal to its power to each opponent",
        )
        .interaction(&[ELEMENTAL])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[PATH, ELEMENTAL, ELEMENTAL])
        .actions(&[
            ME.casts(PATH),
            Resolve,
            ME.controls(PATH, 1),
            ME.casts(ELEMENTAL),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.life(20),
        ]),
        Scenario::new("An exiled Elemental owned by an opponent returns to that opponent's hand")
            .interaction(&[ELEMENTAL, Card::ActOfTreason, Card::Unsummon])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .hand(P0, &[PATH, Card::ActOfTreason, Card::Unsummon])
            .battlefield(P1, &[ELEMENTAL])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.controls(ELEMENTAL, 1),
                ME.casts(PATH),
                THEM.has(Zone::Exile, ELEMENTAL, 1),
                Resolve,
                ME.casts(Card::Unsummon),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, ELEMENTAL, 1),
                ME.has(Zone::Hand, ELEMENTAL, 0),
            ]),
    ];
}
