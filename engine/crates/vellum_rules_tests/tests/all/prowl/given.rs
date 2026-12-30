//! Prowl that a rule change gives spells: "Goblin spells you cast have prowl {1}."

use vellum_card::{ChosenKind, Replacement};
use vellum_kernel::chosen::ChosenValue;

use super::*;

/// The number of the one granted cost of these games.
pub(super) const GIVEN: Castings = Castings::NONE.with_keyed(0);

/// "Goblin spells you cast have prowl {1}."
pub(super) static GIVER: CardDef = vellum_card::card(
    "Test Prowl Giver",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have(
            Players::You,
            Filter::Subtype(Subtype::Goblin),
            CostKeyword::Prowl,
            ManaCost::generic(1),
        ))])],
);
/// A {4} 2/2 Goblin Zombie that prints no prowl.
static GOBLIN_ZOMBIE: CardDef = vellum_card::card(
    "Test Goblin Zombie",
    &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Goblin, Subtype::Zombie]))],
);
/// A 2/2 Goblin with no mana cost.
static COSTLESS: CardDef = vellum_card::card(
    "Test Costless Goblin",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .subtypes(Subtypes::of(&[Subtype::Goblin]))],
);
static ZOMBIE: CardDef = vellum_card::card(
    "Test Zombie",
    &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Zombie]))],
);
/// "Creatures you control are Goblins in addition to their other types. The same is true for
/// creature spells you control and creature cards you own that aren't on the battlefield."
static GOBLIN_MAKER: CardDef = vellum_card::card(
    "Test Goblin Maker",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Goblin)],
        })])],
);
/// The same, for the creature type its controller chose as it entered.
static TYPE_CHOOSER: CardDef = vellum_card::card(
    "Test Type Chooser",
    &[FOUR.types(Types::ENCHANTMENT).abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &GOBLIN_ZOMBIE,
    &COSTLESS,
    &ZOMBIE,
    &GOBLIN,
    &CHANGELING,
    &BEAR,
    &GOBLIN_MAKER,
    &TYPE_CHOOSER,
]);
const DECK: &Decklist = &[
    (28, LAND.name),
    (2, GIVER.name),
    (2, GOBLIN_ZOMBIE.name),
    (1, COSTLESS.name),
    (2, ZOMBIE.name),
    (1, GOBLIN.name),
    (1, CHANGELING.name),
    (1, BEAR.name),
    (1, GOBLIN_MAKER.name),
    (1, TYPE_CHOOSER.name),
];

/// A game where P0 has one land and what gives Goblin spells prowl.
fn given_game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
    (g, giver)
}

/// The Zombie shares a type with the Goblin Zombie spell alone. The bear has no creature type.
#[test]
fn any_creature_type_the_given_spell_prints_turns_it_on() {
    for (source, turned_on) in [
        (GOBLIN.name, true),
        (ZOMBIE.name, true),
        (CHANGELING.name, true),
        (BEAR.name, false),
    ] {
        let (mut g, _) = given_game();
        let given = g.give(g.me, GOBLIN_ZOMBIE.name, Zone::Hand);
        let other = g.give(g.me, ZOMBIE.name, Zone::Hand);
        assert!(!offered(&mut g, given, GIVEN), "nothing was dealt damage");
        connects(&mut g, source);
        assert_eq!(offered(&mut g, given, GIVEN), turned_on, "{source}");
        assert!(!offered(&mut g, other, GIVEN), "no Goblin spell");
    }
}

/// See CR 702.73a: a changeling shares a creature type with any source that has one.
#[test]
fn a_spell_of_every_creature_type_needs_a_source_that_has_one() {
    for (source, turned_on) in [(GOBLIN.name, true), (ZOMBIE.name, true), (BEAR.name, false)] {
        let (mut g, _) = given_game();
        let spell = g.give(g.me, CHANGELING.name, Zone::Hand);
        connects(&mut g, source);
        assert_eq!(offered(&mut g, spell, GIVEN), turned_on, "{source}");
    }
}

/// A Zombie card that an effect makes a Goblin spell too is given prowl, and either type counts.
#[test]
fn a_spell_that_an_effect_makes_a_goblin_is_given_prowl() {
    for source in [GOBLIN.name, ZOMBIE.name] {
        let (mut g, _) = given_game();
        let spell = g.give(g.me, ZOMBIE.name, Zone::Hand);
        connects(&mut g, source);
        assert!(!offered(&mut g, spell, GIVEN), "{source}: no Goblin yet");
        g.give(g.me, GOBLIN_MAKER.name, Zone::Battlefield);
        assert!(offered(&mut g, spell, GIVEN), "{source}");
    }
}

/// With Zombie chosen, the Goblin Zombie spell and the bear share only the chosen type; with Goblin
/// chosen, the Zombie card is a Goblin spell as well.
#[test]
fn a_creature_type_that_a_player_chose_counts() {
    for (chosen, spell) in [
        (Subtype::Zombie, GOBLIN_ZOMBIE.name),
        (Subtype::Goblin, ZOMBIE.name),
    ] {
        let (mut g, _) = given_game();
        let chooser = g.give(g.me, TYPE_CHOOSER.name, Zone::Battlefield);
        let (number, _) = (g.t.subtypes().creature_types())
            .find(|&(_, subtype)| subtype == chosen)
            .unwrap();
        g.s.choose_anew(chooser, ChosenValue::CreatureType(Some(number)))
            .unwrap();
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        let spell = g.give(g.me, spell, Zone::Hand);
        assert!(!offered(&mut g, spell, GIVEN), "nothing was dealt damage");
        connects(&mut g, BEAR.name);
        assert!(offered(&mut g, spell, GIVEN), "{chosen:?}");
    }
}

/// The spell is given prowl as it is proposed, whoever controlled the giver as damage was dealt.
#[test]
fn only_who_controls_the_giver_now_has_its_prowl() {
    let (mut g, giver) = given_game();
    let spell = g.give(g.me, GOBLIN_ZOMBIE.name, Zone::Hand);
    connects(&mut g, GOBLIN.name);
    assert!(offered(&mut g, spell, GIVEN));
    g.s.board().set_controller(giver, g.them);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert!(!offered(&mut g, spell, GIVEN), "another player controls it");
    g.s.board().set_controller(giver, g.me);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert!(offered(&mut g, spell, GIVEN));
    dies(&mut g, giver);
    assert!(!offered(&mut g, spell, GIVEN), "it left the battlefield");
}

/// A card with no mana cost can be cast for an alternative cost (see CR 118.6a), which must be
/// paid.
#[test]
fn a_spell_with_no_mana_cost_is_cast_for_the_prowl_it_is_given() {
    let (mut g, _) = given_game();
    let spell = g.give(g.me, COSTLESS.name, Zone::Hand);
    let second = g.give(g.me, GOBLIN_ZOMBIE.name, Zone::Hand);
    connects(&mut g, GOBLIN.name);
    assert!(!offered(&mut g, spell, Castings::NONE));
    g.pick(with(spell, GIVEN));
    finish_casting(&mut g, None);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    // The one land is tapped.
    assert!(!offered(&mut g, second, GIVEN));
}
