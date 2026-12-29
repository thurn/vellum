// Generated from the card store by `just card header`: notes go below the end marker.
//! Will of the Jeskai {3}{R}
//! Sorcery
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Each player may discard their hand and draw five cards.
//! • Each instant and sorcery card in your graveyard gains flashback until end of turn. The
//! flashback cost is equal to its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_COMMANDER: Condition =
    exists(&permanents(Filter::All(&[yours(), Filter::Commander])));

pub static CARD: CardDef = Printed::WillOfTheJeskai
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &for_each_player(
                    each_player(),
                    &may(
                        that_player(),
                        &sequence(&[
                            discard_cards(hand_of(&that_player())),
                            draw(that_player(), 5),
                        ]),
                    ),
                ),
                &[],
            ),
            Mode::new(
                &gain_flashback(Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
                }),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: CONTROLS_COMMANDER,
            max: 2,
            optional: true,
        }),
    )])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILL: &str = Card::WillOfTheJeskai;
    const COMMANDER: &str = Prop::Vanilla;
    const BOLT: &str = Card::LightningBolt;
    const PROSPECTOR: &str = Card::SkirkProspector;
    const THREATEN: &str = Card::Threaten;

    const fn mode(player: Player, index: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n: index })
    }

    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[COMMANDER])
        .command_zone(P1, &[Prop::Flier])
        .command_zone(P2, &[Prop::GreenCreature])
        .library(P0, &[Card::Mountain; 8])
        .library(P1, &[Card::Plains; 8])
        .library(P2, &[Card::Forest; 8]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("Will of the Jeskai lets empty hands draw and gives discarded spells flashback")
            .interaction(&[BOLT])
            .command_zone(P0, &[])
            .commander(P0, COMMANDER)
            .battlefield(
                P0,
                &[
                    COMMANDER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[WILL, BOLT])
            .hand(P1, &[])
            .hand(P2, &[Card::Island])
            .actions(&[
                ME.casts(WILL),
                mode(ME, 0),
                mode(ME, 1),
                Resolve,
                // APNAP order: P0 discards Bolt and draws 5; P1 with empty hand opts in and draws 5;
                // P2 declines and keeps Island.
                ME.yes(),
                THEM.yes(),
                Player(P2).no(),
                ME.has(Zone::Graveyard, BOLT, 1),
                ME.has(Zone::Hand, Card::Mountain, 5),
                THEM.has(Zone::Hand, Card::Plains, 5),
                Player(P2).has(Zone::Hand, Card::Island, 1),
                // Mode 2 ran after Mode 1, so Bolt discarded in Mode 1 has flashback.
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(37),
                ME.has(Zone::Exile, BOLT, 1),
            ]),
        POD.titled(
            "Will of the Jeskai locks both modes even if the commander is sacrificed to pay mana",
        )
        .interaction(&[PROSPECTOR])
        .command_zone(P0, &[])
        .commander(P0, PROSPECTOR)
        .battlefield(
            P0,
            &[PROSPECTOR, Card::Mountain, Card::Mountain, Card::Mountain],
        )
        .hand(P0, &[WILL])
        .actions(&[
            ME.casts(WILL),
            mode(ME, 0),
            mode(ME, 1),
            // Vellum sacrifices the Goblin commander to Skirk Prospector's mana ability to pay {R}
            // during casting; returning it to the command zone does not undo the locked modes.
            ME.yes(),
            ME.has(Zone::Command, PROSPECTOR, 1),
            Resolve,
            ME.yes(),
            THEM.no(),
            Player(P2).no(),
            ME.has(Zone::Hand, Card::Mountain, 5),
        ]),
        POD.titled("Will of the Jeskai counts a stolen commander for both modes")
            .interaction(&[THREATEN])
            .command_zone(P1, &[])
            .commander(P1, Prop::Flier)
            .battlefield(P0, &[Card::Mountain; 7])
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[THREATEN, WILL])
            .actions(&[
                ME.casts(THREATEN),
                Resolve,
                ME.casts(WILL),
                mode(ME, 0),
                mode(ME, 1),
                Resolve,
                ME.yes(),
                THEM.no(),
                Player(P2).no(),
                ME.has(Zone::Hand, Card::Mountain, 5),
            ]),
    ];
}
