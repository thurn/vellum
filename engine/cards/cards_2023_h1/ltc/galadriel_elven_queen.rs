// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadriel, Elven-Queen {2}{G}{U}
//! Legendary Creature — Elf Noble, 4/5
//!
//! Will of the council — At the beginning of combat on your turn, if another Elf entered the
//! battlefield under your control this turn, starting with you, each player votes for dominion or
//! guidance. If dominion gets more votes, the Ring tempts you, then you put a +1/+1 counter on your
//! Ring-bearer. If guidance gets more votes or the vote is tied, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOMINION: Amount = Amount::Votes(0);
const GUIDANCE: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::GaladrielElvenQueen
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::EnteredThisTurnUnder {
                players: Players::You,
                filter: &Filter::Subtype(Subtype::Elf),
                another: true,
            })
            .effect(&Effect::vote(
                &["dominion", "guidance"],
                &if_else(
                    Condition::Compare(DOMINION, Comparison::MoreThan, GUIDANCE),
                    &sequence(&[
                        ring_tempts(you()),
                        add_counters(
                            permanents(Filter::RingBearer(&Players::You)),
                            CounterKind::PlusOne,
                            1,
                        ),
                    ]),
                    &draw(you(), 1),
                ),
            )),
    ])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GALADRIEL: &str = Card::GaladrielElvenQueen;
    const ELF: &str = Card::LlanowarElves;
    const FOREST: &str = Card::Forest;
    const DOMINION: u8 = 0;
    const GUIDANCE: u8 = 1;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Galadriel draws a card on a tied vote after another Elf entered")
                .interaction(&[ELF])
                .battlefield(P0, &[GALADRIEL, FOREST])
                .hand(P0, &[ELF])
                .library(P0, &[FOREST; 2])
                .actions(&[
                    ME.casts(ELF),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    Resolve,
                    ME.chooses_number(DOMINION),
                    THEM.chooses_number(GUIDANCE),
                    ME.has(Zone::Hand, FOREST, 1),
                    ME.ring_level(0),
                ]),
        ];
}
