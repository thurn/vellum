//! Beholding ([CR 701.4a]): "“Behold a [quality]” means “Reveal a [quality] card from your hand
//! or choose a [quality] permanent you control on the battlefield.”" And anchor words
//! ([CR 614.12c]): a permanent has only the abilities after the word it chose as it entered.
//!
//! [CR 614.12c]: https://yawgatog.com/resources/magic-rules/#R61412c
//! [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a

use vellum_card::prelude::*;
use vellum_card::{CostPart, Subject, SubtypeWords};

use super::LAND;
use super::cast::Game;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, Decklist, Opt, Profile, Slot};

const DRAGON: Filter = Filter::Subtype(Subtype::Dragon);

const fn dragon(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Dragon])),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

/// A Dragon, too dear to cast.
static WYRM: CardDef = card(
    "Test Wyrm",
    &[Face {
        cost: ManaCost::generic(9),
        ..dragon(&[])
    }],
);

/// A Dragon with "Sacrifice this creature: Add {C}."
static HOARD: CardDef = card(
    "Test Hoard",
    &[Face {
        cost: ManaCost::generic(9),
        ..dragon(&[Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::of(ManaColor::Colorless, 1),
        )])
    }],
);

/// {1} sorcery: "As an additional cost to cast this spell, you may behold a Dragon. If a Dragon
/// was beheld, you gain 2 life."
static TRIBUTE: CardDef = card(
    "Test Tribute",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::Additional {
            cost: ManaCost::NONE,
            parts: &[CostPart::behold(&DRAGON)],
        }],
        abilities: &[Ability::spell().effect(&if_then(
            Condition::Paid(CastingKind::Additional),
            &gain_life(you(), 2),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {1} sorcery: "As an additional cost to cast this spell, behold a Dragon or pay {1}. You gain 1
/// life.", as Caustic Exhale's cost.
static TOLL: CardDef = card(
    "Test Toll",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        additional_cost: &[CostPart::OneOf(&[
            Cost::of_parts(&[CostPart::behold(&DRAGON)]),
            Cost::mana(ManaCost::generic(1)),
        ])],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(creature()));

const fn siege(anchors: &'static [&'static str], abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        anchors,
        abilities,
        ..Face::EMPTY
    }
}

/// "Choose Day or Night. • Day — When a creature enters, you gain 1 life. • Night — When a
/// creature enters, you gain 4 life."
static FIRST: CardDef = card(
    "Test First Siege",
    &[siege(
        &["Day", "Night"],
        &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
            Ability::triggered(&ENTERS)
                .effect(&gain_life(you(), 1))
                .anchored(0),
            Ability::triggered(&ENTERS)
                .effect(&gain_life(you(), 4))
                .anchored(1),
        ],
    )],
);

/// The same, whose Day ability gains 9 life.
static SECOND: CardDef = card(
    "Test Second Siege",
    &[siege(
        &["Day", "Night"],
        &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
            Ability::triggered(&ENTERS)
                .effect(&gain_life(you(), 9))
                .anchored(0),
            Ability::triggered(&ENTERS)
                .effect(&gain_life(you(), 4))
                .anchored(1),
        ],
    )],
);

/// Sorcery: "Target enchantment becomes a copy of another target enchantment."
static WEAVE: CardDef = card(
    "Test Weave",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)),
                TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)),
            ])
            .effect(&become_copy(
                nth_target(0),
                nth_target(1),
                Duration::EndOfTurn,
            ))],
        ..Face::EMPTY
    }],
);

/// "You may have this enchantment enter as a copy of any enchantment."
static ECHO: CardDef = card(
    "Test Echo",
    &[siege(
        &[],
        &[Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::ENCHANTMENT),
            None,
        ))],
    )],
);

/// A free 1/1 creature.
static SQUIRE: CardDef = card(
    "Test Squire",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WYRM, &HOARD, &TRIBUTE, &TOLL, &FIRST, &SECOND, &WEAVE, &ECHO, &SQUIRE,
]);
const DECK: &Decklist = &[
    (28, "Test Land"),
    (2, "Test Wyrm"),
    (1, "Test Hoard"),
    (1, "Test Tribute"),
    (1, "Test Toll"),
    (2, "Test First Siege"),
    (1, "Test Second Siege"),
    (1, "Test Weave"),
    (1, "Test Echo"),
    (2, "Test Squire"),
];

/// A game at its starting player's main phase with `lands` untapped lands of theirs.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

fn cast_with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    let d = g.decide();
    (0..d.len()).any(|i| d.candidates.option(crate::facade::Choice(i as u16)) == Some(opt))
}

fn life(g: &Game) -> i32 {
    i32::from(g.s.player(g.me).life())
}

const BEHOLD: Castings = Castings::only(0);

/// The card picked is revealed and stays in the hand; the others stay hidden.
#[test]
fn a_card_beheld_is_shown_to_the_opponent_and_stays_in_hand() {
    let mut g = game(1);
    let (me, them) = (g.me, g.them);
    let cards = [
        g.give(me, WYRM.name, Zone::Hand),
        g.give(me, HOARD.name, Zone::Hand),
    ];
    let spell = g.give(me, TRIBUTE.name, Zone::Hand);
    for card in cards {
        g.s.board().set_known(them, card, false);
    }
    g.pick(cast_with(spell, BEHOLD));
    assert_eq!(g.decide().prompt.purpose, Purpose::Behold);
    g.pick_object(cards[0]);
    assert!(g.s.knows(them, cards[0]));
    assert!(!g.s.knows(them, cards[1]));
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Hand);
    let before = life(&g);
    g.pass_both();
    assert_eq!(life(&g), before + 2);
}

/// One object is picked from the hand and the battlefield together, and a permanent beheld is
/// neither tapped nor moved.
#[test]
fn a_permanent_beheld_is_only_chosen() {
    let mut g = game(1);
    let (me, them) = (g.me, g.them);
    let in_hand = g.give(me, WYRM.name, Zone::Hand);
    let in_play = g.give(me, HOARD.name, Zone::Battlefield);
    let theirs = g.give(them, WYRM.name, Zone::Battlefield);
    let spell = g.give(me, TRIBUTE.name, Zone::Hand);
    g.s.board().set_known(them, in_hand, false);
    g.pick(cast_with(spell, BEHOLD));
    let d = g.decide();
    let offered: Vec<Slot> = d.object_candidates().collect();
    assert!(offered.contains(&in_hand) && offered.contains(&in_play));
    assert!(!offered.contains(&theirs));
    g.pick_object(in_play);
    assert_eq!(g.s.object(in_play).zone(), Zone::Battlefield);
    assert!(!g.s.object(in_play).is_tapped());
    assert!(!g.s.knows(them, in_hand));
}

/// A player with no Dragon can't choose to behold one (see CR 118.3).
#[test]
fn beholding_needs_an_object_of_the_quality() {
    let mut g = game(1);
    let spell = g.give(g.me, TRIBUTE.name, Zone::Hand);
    g.give(g.them, WYRM.name, Zone::Battlefield);
    assert!(offered(&mut g, cast_with(spell, Castings::NONE)));
    assert!(!offered(&mut g, cast_with(spell, BEHOLD)));
}

/// The only Dragon can't be sacrificed for the spell's mana and then be beheld: mana abilities
/// are activated before costs are paid (see CR 601.2g).
#[test]
fn a_dragon_spent_for_mana_cannot_be_beheld() {
    let mut g = game(0);
    let me = g.me;
    g.give(me, HOARD.name, Zone::Battlefield);
    let spell = g.give(me, TRIBUTE.name, Zone::Hand);
    assert!(offered(&mut g, cast_with(spell, Castings::NONE)));
    assert!(!offered(&mut g, cast_with(spell, BEHOLD)));
    g.give(me, WYRM.name, Zone::Hand);
    assert!(offered(&mut g, cast_with(spell, BEHOLD)));
}

/// "Behold a Dragon or pay {1}": without a Dragon the mana is paid, and with one the spell can be
/// cast for its mana cost alone.
#[test]
fn beholding_is_one_alternative_of_a_choice_of_costs() {
    let mut g = game(1);
    let me = g.me;
    let spell = g.give(me, TOLL.name, Zone::Hand);
    let wyrm = g.give(me, WYRM.name, Zone::Hand);
    g.s.board().set_known(g.them, wyrm, false);
    g.pick(cast_with(spell, Castings::NONE));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert!(g.s.knows(g.them, wyrm));

    // Another land pays {1} more, and nothing is asked with no Dragon to behold.
    for (lands, castable) in [(1, false), (2, true)] {
        let mut g = game(lands);
        let spell = g.give(g.me, TOLL.name, Zone::Hand);
        assert_eq!(offered(&mut g, cast_with(spell, Castings::NONE)), castable);
    }
}

/// Casts the enchantment `name` and answers its choice of word, by its place on the face.
fn enters(g: &mut Game, name: &str, word: usize) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast_with(slot, Castings::NONE));
    g.pass_both();
    choose_word(g, word);
    slot
}

fn choose_word(g: &mut Game, word: usize) {
    let d = g.decide();
    assert_eq!((d.prompt.purpose, d.len()), (Purpose::Anchor, 2));
    g.choose(crate::facade::Choice(word as u16));
}

/// How much life a creature entering gains.
fn gained(g: &mut Game) -> i32 {
    let before = life(g);
    let slot = g.give(g.me, SQUIRE.name, Zone::Hand);
    g.pick(cast_with(slot, Castings::NONE));
    g.pass_both();
    // Two triggers at once are put on the stack in an order their controller chooses.
    if g.decide().prompt.purpose == Purpose::TriggerOrder {
        g.choose(crate::facade::Choice(0));
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    life(g) - before
}

/// Only the ability after the chosen word exists.
#[test]
fn a_permanent_has_the_ability_of_its_word_alone() {
    for (word, gains) in [(0, 1), (1, 4)] {
        let mut g = game(0);
        enters(&mut g, FIRST.name, word);
        assert_eq!(gained(&mut g), gains);
    }
}

/// The choice is linked to the abilities of the card that asked it (see CR 607.2m), so a Siege
/// that becomes a copy of another has neither ability, though the words are the same.
#[test]
fn a_word_chosen_for_one_card_says_nothing_of_another() {
    let mut g = game(0);
    let first = enters(&mut g, FIRST.name, 0);
    let second = g.give(g.me, SECOND.name, Zone::Battlefield);
    let weave = g.give(g.me, WEAVE.name, Zone::Hand);
    g.pick(cast_with(weave, Castings::NONE));
    g.pick_object(first);
    g.pick_object(second);
    g.pass_both();
    assert_eq!(g.s.name(&g.t, first), SECOND.name);
    assert_eq!(gained(&mut g), 0);
}

/// A permanent that enters as a copy chooses for itself.
#[test]
fn a_copy_that_enters_chooses_its_own_word() {
    let mut g = game(0);
    let first = enters(&mut g, FIRST.name, 0);
    let echo = g.give(g.me, ECHO.name, Zone::Hand);
    g.pick(cast_with(echo, Castings::NONE));
    g.pass_both();
    g.pick(Opt::Object(first));
    choose_word(&mut g, 1);
    assert_eq!(gained(&mut g), 1 + 4);
}
