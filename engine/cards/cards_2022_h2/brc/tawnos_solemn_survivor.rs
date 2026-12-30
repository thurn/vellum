// Generated from the card store by `just card header`: notes go below the end marker.
//! Tawnos, Solemn Survivor {1}{U}
//! Legendary Creature — Human Artificer, 1/3
//!
//! {2}, {T}: Create a token that's a copy of up to one target artifact token you control. Mill two
//! cards.
//! {1}{W}{U}{B}, {T}, Sacrifice two artifact tokens, Exile an artifact or creature card from your
//! graveyard: Create a token that's a copy of the exiled card, except it's an artifact in addition
//! to its other types. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_TOKEN: Filter = Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Token]);

pub static CARD: CardDef = Printed::TawnosSolemnSurvivor
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), yours(), Filter::Token]),
            ))
            .effect(&sequence(&[create_copy(you(), target()), mill(you(), 2)])),
        Ability::activated(Cost::of(
            mana("{1}{W}{U}{B}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_n(ARTIFACT_TOKEN, 2),
                CostPart::exile(
                    1,
                    Zone::Graveyard,
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                ),
            ],
        ))
        .as_a_sorcery()
        .effect(&create_copy_except(
            you(),
            Objects::Paid(CostAction::Exile),
            ExceptIx::new(0),
        )),
    ])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAWNOS: &str = Card::TawnosSolemnSurvivor;
    const BEARS: &str = Prop::GreenCreature;
    /// The card that says what a Treasure token is.
    const STRIKE: &str = Card::StrikeItRich;
    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The added artifact type is a copiable value, so the token is one that the first ability
        // may target, and the copy of it is an artifact too.
        Scenario::new("Tawnos copies the token made of the exiled card")
            .interaction(&[STRIKE])
            .hand(P1, &[STRIKE])
            .permanents(
                P0,
                &[
                    Permanent::new(TAWNOS),
                    Permanent::token(TREASURE),
                    Permanent::token(TREASURE),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Island),
                ],
            )
            .graveyard(P0, &[BEARS])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.activates(TAWNOS, 1),
                ME.controls(TREASURE, 0),
                ME.has(Zone::Exile, BEARS, 1),
                Resolve,
                ME.token_pt(BEARS, 2, 2),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(TAWNOS, 0),
                ME.target_count(1),
                Resolve,
                ME.controls(BEARS, 2),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
        // With no target chosen no token is made, and the rest of the ability still happens.
        Scenario::new("Tawnos mills with no target")
            .interaction(&[STRIKE])
            .hand(P1, &[STRIKE])
            .permanents(
                P0,
                &[
                    Permanent::new(TAWNOS),
                    Permanent::token(TREASURE),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                ],
            )
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.activates(TAWNOS, 0),
                ME.target_count(0),
                Resolve,
                ME.controls(TREASURE, 1),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
    ];
}
