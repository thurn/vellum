// Generated from the card store by `just card header`: notes go below the end marker.
//! The City on the Edge of Forever {3}{W}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — All artifacts and creatures phase out. Create a 0/1 white Human creature token with
//! "Permanents can't phase in." (Treat phased-out permanents and anything attached to them as
//! though they don't exist.)
//! II — You draw two cards and each player loses 2 life.
//! III — Sacrifice a creature token. If you do, you gain 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN: CardDef = Token::HumanToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantPhaseIn(permanents(Filter::Any)),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::TheCityOnTheEdgeOfForever
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            phase_out(permanents(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            ))),
            create_tokens(you(), &HUMAN, 1),
        ])),
        Ability::chapter(2).effect(&sequence(&[draw(you(), 2), lose_life(each_player(), 2)])),
        Ability::chapter(3).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::All(&[creature(), Filter::Token]), 1),
            if_then(if_you_do(), &gain_life(you(), 5)),
        ])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&HUMAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::TheCityOnTheEdgeOfForever;
    const HUMAN: &str = "Human Token";
    const BEARS: &str = Prop::Vanilla;
    const OUT: &str = Card::OutOfTime;
    const DISENCHANT: &str = Card::Disenchant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature phases in only after the last chapter sacrifices the Human")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[SELF])
            .library(P0, &[Card::Island; 8])
            .library(P1, &[Card::Island; 8])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.controls(HUMAN, 1),
                THEM.controls(BEARS, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(BEARS, 0),
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.controls(BEARS, 0),
                ME.life(18),
                THEM.life(18),
                advance_to(5, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(HUMAN, 0),
                ME.life(23),
                advance_to(6, TurnStep::PrecombatMain),
                THEM.controls(BEARS, 1),
            ]),
        // The end of "until this enchantment leaves the battlefield" can't phase the creature in.
        Scenario::new("a creature that Out of Time releases stays phased out beside the Human")
            .interaction(&[OUT, DISENCHANT])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[SELF, OUT, DISENCHANT])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(OUT),
                Resolve,
                Resolve,
                THEM.controls(BEARS, 0),
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.controls(HUMAN, 1),
                ME.casts(DISENCHANT),
                ME.targets(OUT),
                Resolve,
                ME.controls(OUT, 0),
                THEM.controls(BEARS, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(BEARS, 0),
            ]),
    ];
}
