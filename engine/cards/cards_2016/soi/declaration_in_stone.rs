// Generated from the card store by `just card header`: notes go below the end marker.
//! Declaration in Stone {1}{W}
//! Sorcery
//!
//! Exile target creature and all other creatures its controller controls with the same name as that
//! creature. That player investigates for each nontoken creature exiled this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

const THAT: Objects = target();
const THAT_PLAYER: Players = controller_of(THAT);
/// "All other creatures its controller controls with the same name as that creature".
const OTHERS: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &THAT_PLAYER,
    filter: Filter::All(&[creature(), Filter::SameNameAs(&THAT)]),
};
static INVESTIGATE: KeywordEffect = KeywordEffect::InvestigateTimes {
    player: THAT_PLAYER,
    times: &Amount::NontokensExiledThisWay,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::DeclarationInStone
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(Objects::And(&THAT, &OTHERS)),
            Effect::Keyword(&INVESTIGATE),
        ]))])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STONE: &str = Card::DeclarationInStone;
    const PLAINS: &[&str] = &[Card::Plains, Card::Plains];
    const BEAR: &str = Prop::GreenCreature;
    /// The cast for Gemrazer's mutate cost, its first option.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: Card::Gemrazer,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Only the targeted player's creatures with the name go.
        Scenario::new("Declaration in Stone investigates for each creature of the name")
            .seats(3)
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[STONE])
            .battlefield(P1, &[BEAR, BEAR, Prop::Artifact])
            .battlefield(P2, &[BEAR])
            .actions(&[
                ME.casts(STONE),
                ME.targets(BEAR),
                Resolve,
                THEM.has(Zone::Battlefield, BEAR, 0),
                THEM.has(Zone::Exile, BEAR, 2),
                THEM.has(Zone::Battlefield, "Clue Token", 2),
                Player(P2).has(Zone::Battlefield, BEAR, 1),
                Player(P2).has(Zone::Battlefield, "Clue Token", 0),
                ME.has(Zone::Battlefield, "Clue Token", 0),
            ]),
        // A token copy shares the name and is exiled, but only the card is investigated for.
        Scenario::new("Declaration in Stone investigates nothing for a token copy")
            .interaction(&[Card::CacklingCounterpart])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    BEAR,
                ],
            )
            .hand(P0, &[STONE, Card::CacklingCounterpart])
            .actions(&[
                ME.casts(Card::CacklingCounterpart),
                Resolve,
                ME.casts(STONE),
                ME.targets(BEAR),
                Resolve,
                ME.has(Zone::Battlefield, BEAR, 0),
                ME.has(Zone::Exile, BEAR, 1),
                ME.has(Zone::Battlefield, "Clue Token", 1),
            ]),
        // A mutated creature is one creature of two cards (see CR 731.3).
        Scenario::new("Declaration in Stone investigates once for a mutated creature")
            .interaction(&[Card::Gemrazer])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    BEAR,
                ],
            )
            .hand(P0, &[STONE, Card::Gemrazer])
            .actions(&[
                MUTATE,
                Resolve,
                ME.yes(),
                ME.casts(STONE),
                Resolve,
                ME.has_cards(Zone::Exile, 2),
                ME.has(Zone::Battlefield, "Clue Token", 1),
            ]),
        // A token on top of a card makes a token creature (see CR 731.2d).
        Scenario::new("Declaration in Stone investigates nothing for a token mutated over a card")
            .interaction(&[Card::Gemrazer, Card::RaiseTheAlarm])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[STONE, Card::Gemrazer, Card::RaiseTheAlarm])
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                MUTATE,
                Resolve,
                ME.no(),
                ME.casts(STONE),
                ME.targets("Soldier Token"),
                Resolve,
                ME.has_cards(Zone::Exile, 1),
                ME.has(Zone::Battlefield, "Clue Token", 0),
            ]),
        // A card on top of a token makes a nontoken creature (see CR 731.2d).
        Scenario::new("Declaration in Stone investigates once for a card mutated over a token")
            .interaction(&[Card::Gemrazer, Card::RaiseTheAlarm])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[STONE, Card::Gemrazer, Card::RaiseTheAlarm])
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                MUTATE,
                Resolve,
                ME.yes(),
                ME.casts(STONE),
                ME.targets(Card::Gemrazer),
                Resolve,
                ME.has(Zone::Exile, Card::Gemrazer, 1),
                ME.has(Zone::Battlefield, "Soldier Token", 1),
                ME.has(Zone::Battlefield, "Clue Token", 1),
            ]),
        // The player who controls the creature investigates, not its owner or the caster.
        Scenario::new("Declaration in Stone gives the Clue to the creature's controller")
            .interaction(&[Card::ControlMagic])
            .seats(3)
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[STONE])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Card::ControlMagic])
            .battlefield(P2, &[Prop::Flier])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Island])
            .library(P2, &[Card::Island])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::ControlMagic),
                Resolve,
                advance_to(4, TurnStep::PrecombatMain),
                ME.casts(STONE),
                Resolve,
                Player(P2).has(Zone::Exile, Prop::Flier, 1),
                THEM.has(Zone::Battlefield, "Clue Token", 1),
                Player(P2).has(Zone::Battlefield, "Clue Token", 0),
                ME.has(Zone::Battlefield, "Clue Token", 0),
            ]),
        // A face-down creature has no name, so it goes alone (see CR 201.2a).
        Scenario::new("Declaration in Stone exiles only the face-down creature it targets")
            .battlefield(P0, PLAINS)
            .hand(P0, &[STONE])
            .permanents(
                P1,
                &[
                    Permanent::new(BEAR).face_down(),
                    Permanent::new(Prop::Flier).face_down(),
                ],
            )
            .actions(&[
                ME.casts(STONE),
                ME.targets(BEAR),
                Resolve,
                THEM.has(Zone::Exile, BEAR, 1),
                THEM.has_cards(Zone::Exile, 1),
                THEM.has(Zone::Battlefield, "Clue Token", 1),
            ]),
    ];
}
