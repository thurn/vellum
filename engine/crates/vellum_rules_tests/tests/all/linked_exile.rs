//! "Whenever a player casts an instant or sorcery spell from their hand, exile it instead of
//! putting it into a graveyard as it resolves" ([`KeywordEffect::ExileOnResolve`]), with test-only
//! cards: which object the card is linked to, and what else may say where the spell goes.

use vellum_card::definition::card;
use vellum_card::effect::build::{counter, destroy, gain_life, target};
use vellum_card::prelude::{Effect, KeywordEffect, Objects, Players, Replacement};
use vellum_card::{Malformed, Zone as CardZone};
use vellum_kernel::memos::LinkKind;

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{
    Ability, CardDef, Face, ManaCost, Purpose, TargetKind, TargetSpec, Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{ObjectRef, Zone};
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};

const NOTHING: Face = Face::EMPTY.cost(ManaCost::NONE);
const SPELLS: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));
static MARK: KeywordEffect = KeywordEffect::ExileOnResolve(Objects::TriggeredOnIn(CardZone::Stack));

static JOURNAL: CardDef = card(
    "Test Journal",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&Trigger::casts_from(
            Players::EachPlayer,
            SPELLS,
            CardZone::Hand,
        ))
        .effect(&Effect::Keyword(&MARK))])],
);
/// "If a card would be put into a graveyard from anywhere, exile it instead."
static EXILER: CardDef = card(
    "Test Exiler",
    &[NOTHING
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            CardZone::Graveyard,
            CardZone::Exile,
        ))])],
);
const GAIN: Ability = Ability::spell().effect(&gain_life(Players::You, 1));
static PLAIN: CardDef = card(
    "Test Plain",
    &[NOTHING.types(Types::INSTANT).abilities(&[GAIN])],
);
static REBOUND: CardDef = card(
    "Test Rebound",
    &[NOTHING
        .types(Types::SORCERY)
        .abilities(&[GAIN, Ability::rebound()])],
);
static COUNTER: CardDef = card(
    "Test Counter",
    &[NOTHING.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
        .effect(&counter(target()))])],
);
static SHATTER: CardDef = card(
    "Test Shatter",
    &[NOTHING.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(&[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))])
        .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &JOURNAL, &EXILER, &PLAIN, &REBOUND, &COUNTER, &SHATTER,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (3, "Test Journal"),
    (1, "Test Exiler"),
    (3, "Test Plain"),
    (1, "Test Rebound"),
    (1, "Test Counter"),
    (2, "Test Shatter"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// A journal on the battlefield under my control, and the object it is.
fn with_journal() -> (Game, ObjectRef) {
    let mut g = game();
    let journal = g.give(g.me, JOURNAL.name, Zone::Battlefield);
    let object = g.s.object_ref(journal);
    (g, object)
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

fn holds(g: &Game, journal: ObjectRef, card: Slot) -> bool {
    g.s.linked(LinkKind::ExiledWith, journal).contains(card)
}

/// The answer that names `slot`.
fn offered(d: &Decision, slot: Slot) -> Choice {
    object_index(d, slot)
        .or_else(|| index_of(d, Opt::Object(slot)))
        .unwrap()
}

#[test]
fn any_players_spell_is_linked_to_the_journal() {
    let (mut g, journal) = with_journal();
    for player in [g.me, g.them] {
        let card = g.give(player, PLAIN.name, Zone::Hand);
        g.main(player);
        g.pick(cast(card));
        g.pass_both();
        assert_eq!(zone(&g, card), Zone::Stack);
        g.pass_both();
        assert_eq!(zone(&g, card), Zone::Exile);
        assert!(holds(&g, journal, card));
    }
}

/// The effect is on the spell once the trigger has resolved, and the card is linked to the object
/// that left and to no later one (see CR 607.2a).
#[test]
fn it_survives_the_journal() {
    let (mut g, journal) = with_journal();
    let card = g.give(g.me, PLAIN.name, Zone::Hand);
    g.pick(cast(card));
    g.pass_both();
    for to in [Zone::Exile, Zone::Battlefield] {
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            journal.slot,
            to,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    }
    g.pass_both();
    assert_eq!(zone(&g, card), Zone::Exile);
    assert!(holds(&g, journal, card));
    let returned = g.s.object_ref(journal.slot);
    assert!(!holds(&g, returned, card));
}

/// It is only about the spell resolving (see CR 608.2b).
#[test]
fn a_countered_spell_and_one_with_no_legal_target_go_to_the_graveyard() {
    for (name, response, at_spell) in [
        (PLAIN.name, COUNTER.name, true),
        (SHATTER.name, SHATTER.name, false),
    ] {
        let (mut g, journal) = with_journal();
        let artifact = g.give(g.them, JOURNAL.name, Zone::Battlefield);
        let card = g.give(g.me, name, Zone::Hand);
        let answer = g.give(g.them, response, Zone::Hand);
        g.pick(cast(card));
        if g.current().kind != DecisionKind::Priority {
            g.pick_object(artifact);
        }
        // Both journals trigger on the spell, then on the answer, which resolves first.
        g.pass_both();
        g.pass_both();
        g.s.board().set_priority(g.them);
        g.pick(cast(answer));
        if g.current().kind != DecisionKind::Priority {
            g.pick_object(if at_spell { card } else { artifact });
        }
        for _ in 0..8 {
            let d = g.current();
            if d.prompt.purpose == Purpose::Replace {
                g.choose(Choice(0));
            } else if zone(&g, card) == Zone::Stack {
                g.pass_both();
            }
        }
        assert_eq!(zone(&g, card), Zone::Graveyard, "{name}");
        assert!(!holds(&g, journal, card));
    }
}

/// CR 616.1: the spell's controller chooses which of two journals keeps the card.
#[test]
fn the_controller_chooses_between_two_journals() {
    for first in [true, false] {
        let mut g = game();
        let mine = g.give(g.me, JOURNAL.name, Zone::Battlefield);
        let theirs = g.give(g.them, JOURNAL.name, Zone::Battlefield);
        let card = g.give(g.me, PLAIN.name, Zone::Hand);
        g.pick(cast(card));
        for _ in 0..3 {
            g.pass_both();
        }
        let d = g.decide();
        assert_eq!(d.prompt.purpose, Purpose::Replace, "{d:?}");
        assert_eq!((d.player, d.len()), (g.me, 2));
        let (kept, other) = if first {
            (mine, theirs)
        } else {
            (theirs, mine)
        };
        g.choose(offered(&d, kept));
        assert_eq!(zone(&g, card), Zone::Exile);
        assert!(holds(&g, g.s.object_ref(kept), card));
        assert!(!holds(&g, g.s.object_ref(other), card));
    }
}

/// CR 616.1: rebound and an effect that exiles every such card each compete with the journal.
#[test]
fn the_controller_chooses_between_the_journal_and_another_replacement() {
    for (name, exiler) in [(REBOUND.name, false), (PLAIN.name, true)] {
        for linked in [true, false] {
            let (mut g, journal) = with_journal();
            if exiler {
                g.give(g.me, EXILER.name, Zone::Battlefield);
            }
            let card = g.give(g.me, name, Zone::Hand);
            g.pick(cast(card));
            g.pass_both();
            g.pass_both();
            let d = g.decide();
            assert_eq!(d.prompt.purpose, Purpose::Replace, "{name}: {d:?}");
            let shown = if linked { journal.slot } else { card };
            g.choose(offered(&d, shown));
            assert_eq!(zone(&g, card), Zone::Exile, "{name}");
            assert_eq!(holds(&g, journal, card), linked, "{name}");
        }
    }
}

/// The definition check refuses a spell other than the one the ability triggered on.
#[test]
fn the_check_refuses_another_spell() {
    assert!(MARK.check().is_ok());
    let other = KeywordEffect::ExileOnResolve(Objects::This);
    assert!(matches!(other.check(), Err(Malformed::NotYet(_))));
}
