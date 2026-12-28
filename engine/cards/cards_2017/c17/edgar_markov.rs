// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar Markov {3}{R}{W}{B}
//! Legendary Creature — Vampire Knight, 4/4
//!
//! Eminence — Whenever you cast another Vampire spell, if Edgar is in the command zone or on the
//! battlefield, create a 1/1 black Vampire creature token.
//! First strike, haste
//! Whenever Edgar attacks, put a +1/+1 counter on each Vampire you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static VAMPIRE: CardDef = Token::VampireTokenB.card();

const VAMPIRES: Filter = Filter::Subtype(Subtype::Vampire);

pub static CARD: CardDef =
    Printed::EdgarMarkov
        .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::of(TriggerEvent::Casts, Subject::Another(VAMPIRES)).whose(Players::You)
                },
            )
            .effect(&create_tokens(you(), &VAMPIRE, 1))
            .eminence(),
            whenever_attacks(&add_counters(
                permanents(Filter::All(&[VAMPIRES, yours()])),
                CounterKind::PlusOne,
                1,
            )),
        ])
        .wordings(&[Wording::of(0).short_name(), Wording::of(1).short_name()])
        .card()
        .creating(&[&VAMPIRE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EDGAR: &str = Card::EdgarMarkov;
    /// A 1/1 Vampire for {B}.
    const SEER: &str = Card::VisceraSeer;
    const THEIRS: &str = Prop::Vanilla;

    /// A Commander game in P0's first main phase, with Edgar in P0's command zone.
    const COMMANDED: Scenario = Scenario::new("commanded")
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SEER])
        .command_zone(P0, &[EDGAR])
        .command_zone(P1, &[THEIRS])
        .hand(P0, &[SEER])
        .battlefield(P0, &[Card::Swamp, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        COMMANDED
            .titled("Edgar makes a Vampire from the command zone as you cast a Vampire spell")
            .actions(&[
                ME.casts(SEER),
                stack(2),
                Resolve,
                ME.controls("Vampire Token", 1),
                Resolve,
                ME.controls(SEER, 1),
            ]),
        COMMANDED
            .titled("an opponent's Edgar in the command zone does nothing for your Vampire spell")
            .command_zone(P0, &[THEIRS])
            .command_zone(P1, &[EDGAR])
            .actions(&[
                ME.casts(SEER),
                ME.controls(SEER, 1),
                ME.controls("Vampire Token", 0),
            ]),
    ];
}
