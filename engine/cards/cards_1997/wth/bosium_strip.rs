// Generated from the card store by `just card header`: notes go below the end marker.
//! Bösium Strip {3}
//! Artifact
//!
//! {3}, {T}: Until end of turn, you may cast instant and sorcery spells from the top of your
//! graveyard. If a spell cast this way would be put into a graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOP_SPELLS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastTopOfOwnGraveyardExiling(instant_or_sorcery()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::BosiumStrip
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&Effect::ChangeRule {
            rule: &TOP_SPELLS,
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRIP: &str = Card::BosiumStrip;
    const BOLT: &str = Card::LightningBolt;

    /// Whether player 0 is offered a cast of `card` from their graveyard.
    const fn castable(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Graveyard,
            card,
            available,
        })
    }

    /// The Strip and the mana to activate it and cast two red spells.
    const BOARD: &[&str] = &[
        STRIP,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bösium Strip casts the top instant, exiles it, then casts the next one")
            .interaction(&[BOLT])
            .battlefield(P0, BOARD)
            .graveyard(P0, &[BOLT, BOLT])
            .actions(&[
                castable(BOLT, false),
                ME.activates(STRIP, 0),
                Resolve,
                castable(BOLT, true),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.has(Zone::Exile, BOLT, 1),
                ME.has(Zone::Graveyard, BOLT, 1),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
                ME.has(Zone::Exile, BOLT, 2),
            ]),
        // The first card of a graveyard in a scenario is its top one.
        Scenario::new("Bösium Strip casts nothing from under a creature card")
            .interaction(&[BOLT])
            .battlefield(P0, BOARD)
            .graveyard(P0, &[Prop::Vanilla, BOLT])
            .actions(&[ME.activates(STRIP, 0), Resolve, castable(BOLT, false)]),
        Scenario::new("A countered spell that Bösium Strip let be cast is exiled")
            .interaction(&[BOLT])
            .battlefield(P0, BOARD)
            .graveyard(P0, &[BOLT])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.activates(STRIP, 0),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(Prop::Instant),
                THEM.life(20),
                ME.has(Zone::Exile, BOLT, 1),
            ]),
        Scenario::new("An instant cast from hand after Bösium Strip goes to the graveyard")
            .interaction(&[BOLT])
            .battlefield(P0, BOARD)
            .hand(P0, &[BOLT])
            .actions(&[
                ME.activates(STRIP, 0),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Graveyard, BOLT, 1),
                ME.has(Zone::Exile, BOLT, 0),
            ]),
        Scenario::new("Bösium Strip's permission ends with the turn")
            .interaction(&[BOLT])
            .battlefield(P0, BOARD)
            .graveyard(P0, &[BOLT])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.activates(STRIP, 0),
                Resolve,
                castable(BOLT, true),
                advance_to(3, TurnStep::PrecombatMain),
                castable(BOLT, false),
            ]),
    ];
}
