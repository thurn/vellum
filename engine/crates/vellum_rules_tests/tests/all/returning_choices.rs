//! What a card chooses as it enters when it returns from an exile that lasted until a permanent
//! left the battlefield (CR 610.3, CR 614.12a): its owner is asked, whether that permanent left
//! as a spell resolved, to a state-based action or to pay a cost.

use vellum_card::prelude::*;
use vellum_card::{CostPart, SubtypeWords};
use vellum_kernel::memos::{Link, Memo, ObjectMarks};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::Seat;
use crate::facade::state::CounterKind;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Slot};

const PERMANENT: TargetSpec = TargetSpec::permanent(Filter::Any);

/// "Choose Day or Night. • Day — At the beginning of your upkeep, you gain 1 life. • Night — At
/// the beginning of your upkeep, you gain 4 life."
static SIEGE: CardDef = card(
    "Test Siege",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        anchors: &["Day", "Night"],
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&gain_life(you(), 1))
                .anchored(0),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&gain_life(you(), 4))
                .anchored(1),
        ],
        ..Face::EMPTY
    }],
);

/// A Saga with read ahead and three chapters.
static TOME: CardDef = card(
    "Test Tome",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Saga])),
        keywords: Keywords::READ_AHEAD,
        has_mana_cost: true,
        abilities: &[
            Ability::chapter(1).effect(&gain_life(you(), 1)),
            Ability::chapter(2).effect(&gain_life(you(), 3)),
            Ability::chapter(3).effect(&gain_life(you(), 9)),
        ],
        ..Face::EMPTY
    }],
);

/// The creature the cards are exiled until the leaving of, a 1/1.
static JAILER: CardDef = card(
    "Test Jailer",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

/// "Destroy target permanent. You gain 1 life."
static RUIN: CardDef = card(
    "Test Ruin",
    &[sorcery(&[Ability::spell().target(&PERMANENT).effect(
        &sequence(&[destroy(target()), gain_life(you(), 1)]),
    )])],
);
/// "Target creature gets -1/-1 until end of turn.", which only a state-based action kills with.
static WITHER: CardDef = card(
    "Test Wither",
    &[sorcery(&[Ability::spell().target(&PERMANENT).effect(
        &modify(
            target(),
            &[Modification::minus_pt_by(
                &Amount::Fixed(1),
                &Amount::Fixed(1),
            )],
            Duration::EndOfTurn,
        ),
    )])],
);
/// "As an additional cost to cast this spell, sacrifice a creature. You gain 1 life."
static RITE: CardDef = card(
    "Test Rite",
    &[sorcery(&[Ability::spell().effect(&gain_life(you(), 1))])
        .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SIEGE, &TOME, &JAILER, &RUIN, &WITHER, &RITE]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Siege"),
    (2, "Test Tome"),
    (2, "Test Jailer"),
    (1, "Test Ruin"),
    (1, "Test Wither"),
    (1, "Test Rite"),
];

/// A game in which `g.me` has a jailer, and the slot of that jailer.
fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let jailer = g.give(g.me, JAILER.name, Zone::Battlefield);
    (g, jailer)
}

/// Puts `player`'s card named `name` into exile until `jailer` leaves the battlefield.
fn jailed((player, name): (Seat, &str), g: &mut Game, jailer: Slot) -> Slot {
    let card = g.give(player, name, Zone::Exile);
    let until = Memo::ExiledUntil(Link::to(g.s.object_ref(jailer)));
    g.s.board().remember(card, until).unwrap();
    card
}

/// `g.me` casts `spell`, which has the jailer leave the battlefield: destroyed as it resolves,
/// killed by a state-based action after it, or sacrificed as it is cast.
fn free(g: &mut Game, jailer: Slot, spell: &str) {
    let slot = g.give(g.me, spell, Zone::Hand);
    g.pick(cast(slot));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(jailer);
    }
    if spell != RITE.name {
        g.pass_both();
    }
}

const WAYS: [&str; 3] = [RUIN.name, WITHER.name, RITE.name];

#[test]
fn a_saga_that_returns_starts_on_the_chapter_its_owner_chooses() {
    for way in WAYS {
        let (mut g, jailer) = game();
        let tome = jailed((g.them, TOME.name), &mut g, jailer);
        free(&mut g, jailer, way);
        let d = g.decide();
        assert_eq!(
            (d.player, d.prompt.purpose, d.len()),
            (g.them, Purpose::ReadAhead, 3),
            "{way}: {d:?}"
        );
        assert_eq!(d.about.sole(), Some(tome), "{way}");
        g.pick(Opt::Number(2));
        assert!(g.s.permanent_at(tome).is_some(), "{way}");
        assert_eq!(g.s.counters_of(tome, CounterKind::Lore), 2, "{way}");
        assert_eq!(g.s.controller(tome), g.them, "{way}");
        assert_eq!(g.decide().kind, DecisionKind::Priority, "{way}");
    }
}

#[test]
fn a_siege_that_returns_has_the_word_its_owner_chooses() {
    for way in WAYS {
        let chosen = [0, 1].map(|word| {
            let (mut g, jailer) = game();
            let siege = jailed((g.them, SIEGE.name), &mut g, jailer);
            free(&mut g, jailer, way);
            let d = g.decide();
            assert_eq!(
                (d.player, d.prompt.purpose, d.len()),
                (g.them, Purpose::Anchor, 2),
                "{way}: {d:?}"
            );
            g.choose(Choice(word));
            assert!(g.s.permanent_at(siege).is_some(), "{way}");
            g.s.chosen(siege).unwrap()
        });
        assert_ne!(chosen[0], chosen[1], "{way}");
    }
}

/// CR 610.3c has each return under its owner's control, and CR 101.4 has the active player choose
/// first.
#[test]
fn cards_that_return_together_are_asked_about_in_turn_order() {
    for way in WAYS {
        let (mut g, jailer) = game();
        let theirs = jailed((g.them, SIEGE.name), &mut g, jailer);
        let mine = jailed((g.me, TOME.name), &mut g, jailer);
        free(&mut g, jailer, way);
        assert_eq!(g.decide().player, g.me, "{way}");
        g.pick(Opt::Number(3));
        let d = g.decide();
        assert_eq!(
            (d.player, d.prompt.purpose),
            (g.them, Purpose::Anchor),
            "{way}"
        );
        // Neither has entered while a question is open.
        assert_eq!(g.s.object(theirs).zone(), Zone::Exile, "{way}");
        assert_eq!(g.s.object(mine).zone(), Zone::Exile, "{way}");
        g.choose(Choice(1));
        assert!(g.s.permanent_at(theirs).is_some(), "{way}");
        assert_eq!(g.s.counters_of(mine, CounterKind::Lore), 3, "{way}");
        assert!(g.s.returning().is_empty(), "{way}");
    }
}

/// A card that chooses nothing returns at once, and one exiled from a hand goes back to it.
#[test]
fn a_return_with_nothing_to_ask_asks_nothing() {
    for way in WAYS {
        let (mut g, jailer) = game();
        let bear = jailed((g.them, JAILER.name), &mut g, jailer);
        let held = jailed((g.them, SIEGE.name), &mut g, jailer);
        let to_hand = ObjectMarks::RETURNS_TO_HAND;
        g.s.board().remember(held, Memo::Marks(to_hand)).unwrap();
        free(&mut g, jailer, way);
        assert_eq!(g.decide().kind, DecisionKind::Priority, "{way}");
        assert_eq!(g.s.object(bear).zone(), Zone::Battlefield, "{way}");
        assert_eq!(g.s.object(held).zone(), Zone::Hand, "{way}");
    }
}

/// A permanent that had +1/+1 counters put on it this turn has the mark that a waiting card has in
/// exile. It is no card that returns, so it stays the object it is and keeps its mark.
#[test]
fn a_permanent_given_counters_this_turn_is_not_a_card_that_returns() {
    let (mut g, jailer) = game();
    let put = ObjectMarks::PLUS_ONE_PUT.union(ObjectMarks::COUNTERS_PUT);
    g.s.board().remember(jailer, Memo::Marks(put)).unwrap();
    let before = g.s.object_ref(jailer);
    // A land to play, so that priority is asked for.
    g.give(g.me, LAND.name, Zone::Hand);
    let tome = jailed((g.them, TOME.name), &mut g, jailer);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert_eq!(g.s.object_ref(jailer), before);
    assert!(g.s.marks(jailer).contains(put));
    assert_eq!(g.s.object(tome).zone(), Zone::Exile);
}
