//! A card's colored mana symbols counted (`Condition::ColoredManaSymbolsAtLeast`), and mana added in
//! any combination of its colors (`Effect::AddManaInAnyCombinationOf`), as Omnath, Locus of All
//! says of the top card of its controller's library.

use vellum_card::ObjectAbility;
use vellum_card::effect::build::look_at;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Colors, Condition, Cost, Effect, Face, ManaColor, Players, Types,
    add_mana_in_any_combination_of, card, if_then, mana, return_to_hand, sequence, those,
    top_of_library, you,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const LOOKED: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    if_then(
        Condition::ColoredManaSymbolsAtLeast(those(), 3),
        &add_mana_in_any_combination_of(you(), those(), Amount::Fixed(3)),
    ),
]);

/// "{0}: Look at the top card of your library. If it has three or more colored mana symbols in its
/// mana cost, add three mana in any combination of its colors." The second ability puts the card
/// into its owner's hand first.
static LOCUS: CardDef = card(
    "Test Locus",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::activated(Cost::NONE).effect(&LOOKED),
        Ability::activated(Cost::NONE).effect(&sequence(&[
            return_to_hand(top_of_library(&Players::You, 1)),
            add_mana_in_any_combination_of(you(), those(), Amount::Fixed(3)),
        ])),
    ])],
);

/// An artifact with a mana cost and its colors, a bit each: white, blue, black, red, green.
macro_rules! costing {
    ($name:ident, $title:literal, $cost:literal, $colors:expr) => {
        static $name: CardDef = card(
            $title,
            &[Face {
                colors: Colors($colors),
                ..Face::EMPTY.cost(mana($cost)).types(Types::ARTIFACT)
            }],
        );
    };
}
costing!(MONO, "Test Mono", "{1}{R}{R}{R}", 0b01000);
costing!(HYBRID, "Test Hybrid", "{R/G}{G}{G/W}", 0b11001);
costing!(HALVES, "Test Halves", "{2/W}{2/W}{2/U}", 0b00011);
costing!(PHYREXIAN, "Test Phyrexian", "{B/P}{B/P}{B/P}", 0b00100);
costing!(TWO, "Test Two", "{X}{4}{C}{U}{R}", 0b01010);
costing!(GREY, "Test Grey", "{5}", 0);

static CARDS: CardTable = CardTable::new(&[
    &LOCUS, &MONO, &HYBRID, &HALVES, &PHYREXIAN, &TWO, &GREY, &LAND,
]);
const DECK: &Decklist = &[
    (1, LOCUS.name),
    (2, MONO.name),
    (2, HYBRID.name),
    (2, HALVES.name),
    (2, PHYREXIAN.name),
    (2, TWO.name),
    (2, GREY.name),
    (20, LAND.name),
];

/// Resolves the ability `index` with `name` on top of the library.
fn resolved(name: &str, index: u8) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let locus = g.give(g.me, LOCUS.name, Zone::Battlefield);
    let top = g.on_top(g.me, name);
    g.pick(Opt::Activate {
        slot: locus,
        ability: ObjectAbility::own(index),
    });
    g.pass_both();
    (g, top)
}

/// The colors the open question offers, or none if nothing is asked.
fn offered(g: &mut Game) -> Vec<Opt> {
    let d = g.current();
    if d.kind == DecisionKind::Priority {
        return Vec::new();
    }
    d.candidates.options().collect()
}

fn numbers(colors: &[ManaColor]) -> Vec<Opt> {
    (colors.iter())
        .map(|color| Opt::Number(color.index() as u8))
        .collect()
}

#[test]
fn each_mana_is_one_of_the_cards_colors() {
    use ManaColor::{Blue, Green, Red, White};
    for (name, colors) in [
        (HYBRID.name, &[White, Red, Green][..]),
        (HALVES.name, &[White, Blue][..]),
    ] {
        let (mut g, _) = resolved(name, 0);
        assert_eq!(offered(&mut g), numbers(colors), "{name}");
        for &color in &[colors[0], colors[0], colors[1]] {
            g.pick(Opt::Number(color.index() as u8));
        }
        let pool = g.s.player(g.me).mana();
        assert_eq!((pool[colors[0]], pool[colors[1]]), (2, 1), "{name}");
    }
}

/// With one color there is nothing to choose. A Phyrexian symbol is one colored symbol.
#[test]
fn a_card_of_one_color_adds_three_of_it() {
    for (name, color) in [
        (MONO.name, ManaColor::Red),
        (PHYREXIAN.name, ManaColor::Black),
    ] {
        let (mut g, _) = resolved(name, 0);
        assert_eq!(offered(&mut g), [], "{name}");
        assert_eq!(g.s.player(g.me).mana()[color], 3, "{name}");
    }
}

/// Generic, {X} and colorless symbols don't count, and a land has no mana cost.
#[test]
fn too_few_colored_symbols_add_nothing() {
    for name in [TWO.name, GREY.name, LAND.name] {
        let (mut g, _) = resolved(name, 0);
        assert_eq!(offered(&mut g), [], "{name}");
        for color in ManaColor::ALL {
            assert_eq!(g.s.player(g.me).mana()[color], 0, "{name}");
        }
    }
}

/// The colors of a card the effect has moved are still its colors, and one with none adds none.
#[test]
fn a_moved_cards_colors_are_read_and_no_color_adds_no_mana() {
    let (mut g, top) = resolved(TWO.name, 1);
    assert_eq!(offered(&mut g), numbers(&[ManaColor::Blue, ManaColor::Red]));
    for _ in 0..3 {
        g.pick(Opt::Number(ManaColor::Blue.index() as u8));
    }
    assert_eq!(g.s.object(top).zone(), Zone::Hand);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Blue], 3);
    let (mut g, _) = resolved(GREY.name, 1);
    assert_eq!(offered(&mut g), []);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Colorless], 0);
}
