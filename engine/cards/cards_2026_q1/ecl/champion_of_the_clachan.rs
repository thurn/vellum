// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of the Clachan {3}{W}
//! Creature — Kithkin Knight, 4/5
//!
//! Flash
//! As an additional cost to cast this spell, behold a Kithkin and exile it. (Exile a Kithkin you
//! control or a Kithkin card from your hand.)
//! Other Kithkin you control get +1/+1.
//! When this creature leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionOfTheClachan
    .keywords(Keywords::FLASH)
    .additional_cost(&[CostPart::behold_and_exile(&Filter::Subtype(
        Subtype::Kithkin,
    ))])
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Kithkin),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        when_leaves(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLACHAN: &str = Card::ChampionOfTheClachan;
    const KITHKIN: &str = Card::CennsHeir;
    const KITHKIN_TOKEN: &str = Token::KithkinToken.name;
    const FESTIVAL: &str = Card::ClachanFestival;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Champion of the Clachan exiles a Kithkin from hand, buffs others, and returns it",
        )
        .interaction(&[KITHKIN, Card::Unsummon])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Island,
                KITHKIN,
            ],
        )
        .hand(P0, &[CLACHAN, KITHKIN, Card::Unsummon])
        .actions(&[
            ME.casts(CLACHAN),
            ME.chooses(DecisionKind::ChooseObject, KITHKIN),
            ME.has(Zone::Exile, KITHKIN, 1),
            Resolve,
            ME.controls(CLACHAN, 1),
            ME.pt(KITHKIN, 2, 2),
            ME.casts(Card::Unsummon),
            ME.targets(CLACHAN),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, KITHKIN, 1),
            ME.has(Zone::Hand, CLACHAN, 1),
        ]),
        Scenario::new("A Kithkin token exiled for Champion of the Clachan never returns")
            .interaction(&[Card::Unsummon, KITHKIN_TOKEN, FESTIVAL])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                ],
            )
            .permanents(
                P0,
                &[
                    Permanent::token(KITHKIN_TOKEN),
                    Permanent::token(KITHKIN_TOKEN),
                ],
            )
            .hand(P0, &[CLACHAN, Card::Unsummon])
            .graveyard(P1, &[FESTIVAL])
            .actions(&[
                ME.casts(CLACHAN),
                ME.controls(KITHKIN_TOKEN, 1),
                Resolve,
                ME.casts(Card::Unsummon),
                ME.targets(CLACHAN),
                Resolve,
                Resolve,
                ME.controls(KITHKIN_TOKEN, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("An exiled Kithkin owned by an opponent returns to that opponent's hand")
            .interaction(&[KITHKIN, Card::ActOfTreason, Card::Unsummon])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .hand(P0, &[CLACHAN, Card::ActOfTreason, Card::Unsummon])
            .battlefield(P1, &[KITHKIN])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.controls(KITHKIN, 1),
                ME.casts(CLACHAN),
                THEM.has(Zone::Exile, KITHKIN, 1),
                Resolve,
                ME.casts(Card::Unsummon),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, KITHKIN, 1),
                ME.has(Zone::Hand, KITHKIN, 0),
            ]),
    ];
}
