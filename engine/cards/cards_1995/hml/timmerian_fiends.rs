// Generated from the card store by `just card header`: notes go below the end marker.
//! Timmerian Fiends {1}{B}{B}
//! Creature — Horror, 1/1
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! {B}{B}{B}, Sacrifice this creature: The owner of target artifact may ante the top card of their
//! library. If that player doesn't, exchange ownership of that artifact and Timmerian Fiends. Put
//! the artifact card into your graveyard and Timmerian Fiends from anywhere into that player's
//! graveyard. This change in ownership is permanent.
// End of the generated card header.

use crate::prelude::*;

/// "The owner of target artifact", who decides whoever controls it.
const ITS_OWNER: Players = owner_of(target());

pub static CARD: CardDef = Printed::TimmerianFiends
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::activated(Cost::of(mana("{B}{B}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
            .effect(&sequence(&[
                may(
                    ITS_OWNER,
                    &Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(top_of_library(
                        &ITS_OWNER, 1,
                    )))),
                ),
                if_then(
                    Condition::Not(&Condition::Did),
                    &Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ExchangeOwnership {
                        with: target(),
                        to: Zone::Graveyard,
                    })),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIENDS: &str = Card::TimmerianFiends;
    const ARTIFACT: &str = Prop::Artifact;
    /// The Fiends' ability, after the line about ante.
    const TRADE: u8 = 1;

    /// A player with the Fiends and the mana for them.
    const READY: Scenario = Scenario::setup()
        .for_ante()
        .battlefield(P0, &[FIENDS, Card::Swamp, Card::Swamp, Card::Swamp]);

    /// [`READY`] against a player with an artifact.
    const TRADES: Scenario = READY
        .battlefield(P1, &[ARTIFACT])
        .library(P1, &[Card::Plains, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        TRADES
            .titled("The owner antes nothing, and the artifact trades owners with the Fiends")
            .actions(&[
                ME.activates(FIENDS, TRADE),
                Resolve,
                THEM.no(),
                ME.has(Zone::Graveyard, ARTIFACT, 1),
                ME.has_cards(Zone::Graveyard, 1),
                THEM.has(Zone::Graveyard, FIENDS, 1),
                THEM.has_cards(Zone::Graveyard, 1),
                THEM.controls(ARTIFACT, 0),
                THEM.has_cards(Zone::Ante, 0),
            ]),
        TRADES
            .titled("The owner antes the top card of their library and keeps the artifact")
            .actions(&[
                ME.activates(FIENDS, TRADE),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Ante, Card::Plains, 1),
                THEM.has_cards(Zone::Ante, 1),
                THEM.controls(ARTIFACT, 1),
                ME.has(Zone::Graveyard, FIENDS, 1),
                ME.has_cards(Zone::Ante, 0),
            ]),
        TRADES
            .titled("An owner with an empty library can't ante and is not asked")
            .library(P1, &[])
            .actions(&[
                ME.activates(FIENDS, TRADE),
                Resolve,
                ME.has(Zone::Graveyard, ARTIFACT, 1),
                THEM.has(Zone::Graveyard, FIENDS, 1),
            ]),
        TRADES
            .titled("Nothing happens once the artifact has left the battlefield")
            .permanents(P0, &[Permanent::new(Card::Island); 3])
            .hand(P0, &[Prop::Removal])
            .actions(&[
                ME.activates(FIENDS, TRADE),
                ME.casts(Prop::Removal),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, ARTIFACT, 1),
                THEM.has_cards(Zone::Ante, 0),
                THEM.has(Zone::Graveyard, FIENDS, 0),
                ME.has(Zone::Graveyard, FIENDS, 1),
            ]),
        TRADES
            .titled("Fiends exiled as they are sacrificed still trade owners")
            .battlefield(P1, &[ARTIFACT, Card::LeylineOfTheVoid])
            .interaction(&[Card::LeylineOfTheVoid])
            .actions(&[
                ME.activates(FIENDS, TRADE),
                ME.has(Zone::Exile, FIENDS, 1),
                Resolve,
                THEM.no(),
                // The artifact would go to a graveyard of the Leyline's opponent.
                ME.has(Zone::Exile, ARTIFACT, 1),
                ME.has_cards(Zone::Exile, 1),
                THEM.has(Zone::Graveyard, FIENDS, 1),
            ]),
        // CR 701.12a: "if the entire exchange can't be completed, no part of the exchange occurs."
        READY
            .titled("A player can't exchange their own artifact with themself")
            .battlefield(
                P0,
                &[FIENDS, ARTIFACT, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .library(P0, &[Card::Plains])
            .actions(&[
                ME.activates(FIENDS, TRADE),
                Resolve,
                ME.no(),
                ME.controls(ARTIFACT, 1),
                ME.has(Zone::Graveyard, FIENDS, 1),
                ME.has_cards(Zone::Ante, 0),
            ]),
        // Feldon's Cane shuffles the Fiends into the library, and Chord of Calling, which can't
        // be paid for by them, puts them back onto the battlefield as another object.
        TRADES
            .titled("Fiends that a shuffle and a search put back onto the battlefield are found")
            .battlefield(P0, &[FIENDS, Card::FeldonsCane])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                ],
            )
            .hand(P0, &[Card::ChordOfCalling])
            .library(P0, &[Card::Island, Card::Plains, Card::Mountain])
            .interaction(&[Card::FeldonsCane, Card::ChordOfCalling])
            .actions(&[
                ME.activates(FIENDS, TRADE),
                ME.targets(ARTIFACT),
                ME.activates(Card::FeldonsCane, 0),
                Resolve,
                ME.casts(Card::ChordOfCalling),
                ME.x(3),
                Resolve,
                ME.picks_up_to(FIENDS),
                ME.controls(FIENDS, 1),
                Resolve,
                THEM.no(),
                ME.controls(FIENDS, 0),
                ME.has_cards(Zone::Library, 3),
                ME.has(Zone::Graveyard, ARTIFACT, 1),
                THEM.has(Zone::Graveyard, FIENDS, 1),
            ]),
        // "Timmerian Fiends" is the card that was the copy, not another card of that name.
        Scenario::new("A Clone of the Fiends trades itself, wherever it is by then")
            .for_ante()
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                ],
            )
            .hand(P0, &[Card::Clone, FIENDS])
            .battlefield(P1, &[FIENDS, ARTIFACT, Card::Swamp])
            .library(P1, &[Card::Plains, Card::Island])
            .hand(P1, &[Card::Cremate])
            .interaction(&[Card::Clone, Card::Cremate])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(FIENDS),
                ME.activates(FIENDS, TRADE),
                THEM.casts(Card::Cremate),
                Resolve,
                ME.has(Zone::Exile, Card::Clone, 1),
                Resolve,
                THEM.no(),
                ME.has(Zone::Hand, FIENDS, 1),
                ME.has(Zone::Graveyard, ARTIFACT, 1),
                ME.has_cards(Zone::Exile, 0),
                THEM.has(Zone::Graveyard, Card::Clone, 1),
            ]),
        READY
            .titled("An artifact token is no card and stays with its owner")
            .permanents(P1, &[Permanent::token("Myr Token")])
            .hand(P1, &[Card::MyrMatrix])
            .interaction(&[Card::MyrMatrix])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(FIENDS, TRADE),
                Resolve,
                THEM.no(),
                THEM.controls("Myr Token", 1),
                ME.has(Zone::Graveyard, FIENDS, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        // Only one of the two abilities exchanges anything, so one artifact stays.
        TRADES
            .titled("A token that is a copy of the Fiends trades nothing")
            .battlefield(P0, &[FIENDS])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                ],
            )
            .hand(P0, &[Card::CacklingCounterpart])
            .battlefield(P1, &[ARTIFACT, ARTIFACT])
            .interaction(&[Card::CacklingCounterpart])
            .actions(&[
                ME.casts(Card::CacklingCounterpart),
                Resolve,
                ME.controls(FIENDS, 2),
                ME.activates(FIENDS, TRADE),
                Resolve,
                THEM.no(),
                ME.activates(FIENDS, TRADE),
                Resolve,
                THEM.no(),
                ME.has(Zone::Graveyard, FIENDS, 0),
                ME.has(Zone::Graveyard, ARTIFACT, 1),
                THEM.has(Zone::Graveyard, FIENDS, 1),
                THEM.controls(ARTIFACT, 1),
            ]),
        // The owner is asked, not the controller, and the artifact goes to its new owner.
        TRADES
            .titled("The owner of an artifact that you control decides")
            .battlefield(P0, &[FIENDS])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                ],
            )
            .hand(P0, &[Card::StealArtifact])
            .interaction(&[Card::StealArtifact])
            .actions(&[
                ME.casts(Card::StealArtifact),
                Resolve,
                ME.controls(ARTIFACT, 1),
                ME.activates(FIENDS, TRADE),
                Resolve,
                THEM.no(),
                ME.has(Zone::Graveyard, ARTIFACT, 1),
                THEM.has(Zone::Graveyard, FIENDS, 1),
            ]),
        Scenario::new("In a game of three only the owner of the artifact is asked and trades")
            .seats(3)
            .for_ante()
            .battlefield(P0, &[FIENDS, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[ARTIFACT])
            .library(P2, &[Card::Plains])
            .actions(&[
                ME.activates(FIENDS, TRADE),
                Resolve,
                Player(P2).no(),
                ME.has(Zone::Graveyard, ARTIFACT, 1),
                Player(P2).has(Zone::Graveyard, FIENDS, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
    ];
}
