// Generated from the card store by `just card header`: notes go below the end marker.
//! Brago's Representative {2}{W}
//! Creature — Human Advisor, 1/4
//!
//! While voting, you get an additional vote. (The votes can be for different choices or for the
//! same choice.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VOTES_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::VotesAgain,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::BragosRepresentative
    .abilities(&[Ability::rule_change(&VOTES_AGAIN)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REPRESENTATIVE: &str = Card::BragosRepresentative;
    const CHOICE: &str = Card::TyrantsChoice;
    const PLEA: &str = Card::PleaForPower;
    const BEARS: &str = Card::GrizzlyBears;
    const SWAMP: &str = Card::Swamp;
    const ISLAND: &str = Card::Island;
    const PLAINS: &str = Card::Plains;
    const MOUNTAIN: &str = Card::Mountain;
    /// The places of Tyrant's Choice's words.
    const DEATH: u8 = 0;
    const TORTURE: u8 = 1;
    /// The places of Plea for Power's words.
    const TIME: u8 = 0;
    const KNOWLEDGE: u8 = 1;

    /// Each of these is a vote among two words that offers no way to decline it.
    const P0_MUST_VOTE: Action = Action::assert(Assertion::Decision {
        player: P0,
        kind: DecisionKind::Mode,
        candidates: 2,
    });
    const P1_MUST_VOTE: Action = Action::assert(Assertion::Decision {
        player: P1,
        kind: DecisionKind::Mode,
        candidates: 2,
    });

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Brago's Representative's controller votes twice before the opponent")
            .interaction(&[CHOICE])
            .battlefield(P0, &[SWAMP, SWAMP, REPRESENTATIVE])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[CHOICE])
            .actions(&[
                ME.casts(CHOICE),
                Resolve,
                P0_MUST_VOTE,
                ME.chooses_number(DEATH),
                P0_MUST_VOTE,
                ME.chooses_number(DEATH),
                THEM.chooses_number(TORTURE),
                THEM.life(20),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("An opponent's Brago's Representative gives them two votes after the caster")
            .interaction(&[CHOICE])
            .battlefield(P0, &[SWAMP, SWAMP])
            .battlefield(P1, &[REPRESENTATIVE])
            .hand(P0, &[CHOICE])
            .actions(&[
                ME.casts(CHOICE),
                Resolve,
                ME.chooses_number(TORTURE),
                P1_MUST_VOTE,
                THEM.chooses_number(DEATH),
                P1_MUST_VOTE,
                THEM.chooses_number(DEATH),
                THEM.life(20),
                THEM.has(Zone::Graveyard, REPRESENTATIVE, 1),
            ]),
        Scenario::new(
            "Two Brago's Representatives give their controller three votes of four players",
        )
        .interaction(&[PLEA])
        .seats(4)
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                REPRESENTATIVE,
            ],
        )
        .hand(P0, &[REPRESENTATIVE, PLEA])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(REPRESENTATIVE),
            Resolve,
            ME.casts(PLEA),
            Resolve,
            P0_MUST_VOTE,
            ME.chooses_number(KNOWLEDGE),
            P0_MUST_VOTE,
            ME.chooses_number(KNOWLEDGE),
            P0_MUST_VOTE,
            ME.chooses_number(KNOWLEDGE),
            THEM.chooses_number(TIME),
            Player(P2).chooses_number(TIME),
            Player(P3).chooses_number(TIME),
            // Three votes each is a tie, so the caster draws.
            ME.has(Zone::Hand, ISLAND, 3),
        ]),
        Scenario::new("A stolen Brago's Representative gives its new controller the extra vote")
            .interaction(&[PLEA, Card::ActOfTreason])
            .battlefield(
                P0,
                &[ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .battlefield(P1, &[REPRESENTATIVE])
            .hand(P0, &[Card::ActOfTreason, PLEA])
            .library(P0, &[ISLAND; 3])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.casts(PLEA),
                Resolve,
                ME.chooses_number(KNOWLEDGE),
                ME.chooses_number(KNOWLEDGE),
                THEM.chooses_number(TIME),
                ME.has(Zone::Hand, ISLAND, 3),
            ]),
    ];
}
