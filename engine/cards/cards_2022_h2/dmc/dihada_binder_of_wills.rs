// Generated from the card store by `just card header`: notes go below the end marker.
//! Dihada, Binder of Wills {1}{R}{W}{B}
//! Legendary Planeswalker — Dihada, loyalty 5
//!
//! +2: Up to one target legendary creature gains vigilance, lifelink, and indestructible until your
//! next turn.
//! −3: Reveal the top four cards of your library. Put any number of legendary cards from among them
//! into your hand and the rest into your graveyard. Create a Treasure token for each card put into
//! your graveyard this way.
//! −11: Gain control of all nonland permanents until end of turn. Untap them. They gain haste until
//! end of turn.
//! Dihada, Binder of Wills can be your commander.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "All nonland permanents", whoever controls them.
const NONLAND_PERMANENTS: Objects = permanents(nonland());

pub static CARD: CardDef = Printed::DihadaBinderOfWills
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::VIGILANCE
                        .union(Keywords::LIFELINK)
                        .union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-3)).effect(&sequence(&[
            Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(4),
                take: Taken::ChooseRevealed(&Choose {
                    count: u8::MAX,
                    up_to: true,
                    filter: Filter::Supertypes(Supertypes::LEGENDARY),
                    to: PutTo::Hand { reveal: false },
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Graveyard,
            },
            create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Count(&Objects::PutIntoGraveyardThisWay),
                Arrival::NONE,
            ),
        ])),
        Ability::activated(Cost::loyalty(-11)).effect(&sequence(&[
            modify(
                NONLAND_PERMANENTS,
                &[Modification::Control],
                Duration::EndOfTurn,
            ),
            Effect::Untap(those()),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIHADA: &str = Card::DihadaBinderOfWills;
    const RAGAVAN: &str = Card::RagavanNimblePilferer;
    const LAND: &str = Card::Island;
    const TREASURE: &str = "Treasure Token";

    const TABLE: Scenario = Scenario::setup()
        .library(P0, &[LAND; 6])
        .library(P1, &[LAND; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Dihada makes a Treasure for each card put into the graveyard")
            .interaction(&[RAGAVAN])
            .battlefield(P0, &[DIHADA])
            .library(P0, &[RAGAVAN, LAND, RAGAVAN, LAND, LAND])
            .actions(&[
                ME.activates(DIHADA, 1),
                Resolve,
                ME.picks_up_to(RAGAVAN),
                ME.done_picking(),
                ME.has(Zone::Hand, RAGAVAN, 1),
                ME.has(Zone::Graveyard, RAGAVAN, 1),
                ME.has(Zone::Graveyard, LAND, 2),
                ME.controls(TREASURE, 3),
                ME.has_loyalty(DIHADA, 2),
            ]),
        // "Each card put into your graveyard this way": none is.
        TABLE
            .titled("Dihada makes no Treasure for cards that Rest in Peace exiles")
            .interaction(&[Card::RestInPeace])
            .battlefield(P0, &[DIHADA])
            .battlefield(P1, &[Card::RestInPeace])
            .actions(&[
                ME.activates(DIHADA, 1),
                Resolve,
                ME.has(Zone::Exile, LAND, 4),
                ME.controls(TREASURE, 0),
            ]),
        TABLE
            .titled("Dihada can add loyalty with no legendary creature to target")
            .battlefield(P0, &[DIHADA])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[ME.activates(DIHADA, 0), Resolve, ME.has_loyalty(DIHADA, 7)]),
        TABLE
            .titled("Dihada takes and untaps every nonland permanent, but no land")
            .permanents(
                P0,
                &[Permanent::new(DIHADA).counters(CounterKind::Loyalty, 12)],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(LAND).tapped(),
                ],
            )
            .actions(&[
                ME.activates(DIHADA, 2),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 0),
                THEM.tapped(LAND, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
