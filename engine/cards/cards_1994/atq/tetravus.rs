// Generated from the card store by `just card header`: notes go below the end marker.
//! Tetravus {6}
//! Artifact Creature — Construct, 1/1
//!
//! Flying
//! This creature enters with three +1/+1 counters on it.
//! At the beginning of your upkeep, you may remove any number of +1/+1 counters from this creature.
//! If you do, create that many 1/1 colorless Tetravite artifact creature tokens. They each have
//! flying and "This token can't be enchanted."
//! At the beginning of your upkeep, you may exile any number of tokens created with this creature.
//! If you do, put that many +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TETRAVITE: CardDef = Token::TetraviteToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: Objects::This,
            rule: PermanentRule::CantBeEnchanted,
        },
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::Tetravus
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::RemoveAnyCountersAmong {
                    among: this(),
                    kind: CounterKind::PlusOne,
                },
            )),
            if_then(
                if_you_do(),
                &create_tokens_arriving(you(), &TETRAVITE, Amount::ThatMany, Arrival::NONE),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose_any_number(
                you(),
                permanents(Filter::All(&[Filter::Token, Filter::CreatedWithThis])),
                Prompt::new(Purpose::Choose),
            ),
            exile(those()),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&Objects::ExiledThisWay),
            },
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&TETRAVITE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TETRAVUS: &str = Card::Tetravus;
    const TETRAVITE: &str = Token::TetraviteToken.name;
    const PACIFISM: &str = Card::Pacifism;

    /// The ability that exiles tokens is put on the stack first, so it resolves last.
    const fn exiles_last(player: Player) -> Action {
        player.answers(
            DecisionKind::TriggerOrder,
            Pick::Trigger {
                card: TETRAVUS,
                ability: 2,
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Only the enchant ability says what an Aura spell can target (see CR 702.5a), and an Aura
        // that can't enchant its host is put into its owner's graveyard (see CR 303.4c).
        Scenario::new(
            "Tetravite tokens return to Tetravus, and an Aura can't enchant one that stays",
        )
        .interaction(&[PACIFISM])
        .library(P0, &[Card::Island; 5])
        .library(P1, &[Card::Island; 5])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[Card::Plains, Card::Plains])
        // Tapped, so that it can't attack before the upkeep it is wanted for.
        .permanents(
            P0,
            &[Permanent::new(TETRAVUS)
                .counters(CounterKind::PlusOne, 3)
                .tapped()],
        )
        .permanents(
            P1,
            &[Permanent::new(TETRAVUS).counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            advance_to(1, TurnStep::End),
            ME.passes(),
            exiles_last(THEM),
            Resolve,
            THEM.picks_up_to(TETRAVUS),
            THEM.controls(TETRAVITE, 1),
            Resolve,
            THEM.done_picking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(2, TurnStep::End),
            THEM.passes(),
            exiles_last(ME),
            Resolve,
            ME.picks_up_to(TETRAVUS),
            ME.picks_up_to(TETRAVUS),
            ME.picks_up_to(TETRAVUS),
            ME.controls(TETRAVITE, 3),
            ME.counters(TETRAVUS, CounterKind::PlusOne, 0),
            Resolve,
            // To be done or a Tetravite, of which three are alike: the opponent's isn't offered.
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(TETRAVITE),
            ME.picks_up_to(TETRAVITE),
            ME.done_picking(),
            ME.controls(TETRAVITE, 1),
            ME.counters(TETRAVUS, CounterKind::PlusOne, 2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(PACIFISM),
            ME.targets(TETRAVITE),
            Resolve,
            ME.has(Zone::Graveyard, PACIFISM, 1),
            ME.controls(TETRAVITE, 1),
        ]),
    ];
}
