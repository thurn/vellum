//! A Phyrexian symbol beside symbols of other colors ([CR 107.4f]), as in the {W}{U}{B/P}{R}{G} of
//! Omnath, Locus of All: "A Phyrexian mana symbol represents a cost that can be paid either with
//! one mana of its color or by paying 2 life." Only the black symbol may be paid with life.
//!
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f

use vellum_card::effect::build::{draw, gain_life, you};
use vellum_card::{Cost, ObjectAbility, Players, RuleChange, SpellCost, When, mana};

use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Face, Governed, ManaColor, ManaCost, ManaSet, Purpose, Types,
};
use crate::facade::filter::Filter;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

use ManaColor::{Black, Blue, Green, Red, White};

macro_rules! land {
    ($name:ident, $title:literal, $color:ident) => {
        static $name: CardDef = vellum_card::prelude::card(
            $title,
            &[Face::EMPTY
                .types(Types::LAND)
                .abilities(&[Ability::tap_for_mana(ManaSet::one($color))])],
        );
    };
}
land!(WHITE, "Test White", White);
land!(BLUE, "Test Blue", Blue);
land!(BLACK, "Test Black", Black);
land!(RED, "Test Red", Red);
land!(GREEN, "Test Green", Green);

/// The land that makes each color, by [`ManaColor`] index.
static LANDS: [&CardDef; 5] = [&WHITE, &BLUE, &BLACK, &RED, &GREEN];

/// {W}{U}{B/P}{R}{G}: "Draw a card."
static OMEN: CardDef = vellum_card::prelude::card(
    "Test Omen",
    &[Face::EMPTY
        .cost(mana("{W}{U}{B/P}{R}{G}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&draw(you(), 1))])],
);

/// "{W}{B/P}: You gain 1 life."
static SHRINE: CardDef = vellum_card::prelude::card(
    "Test Shrine",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::mana(mana("{W}{B/P}"))).effect(&gain_life(you(), 1))
        ])],
);

macro_rules! ruling {
    ($name:ident, $title:literal, $rule:expr) => {
        static $name: CardDef = {
            static RULE: RuleChange = $rule;
            vellum_card::prelude::card(
                $title,
                &[Face::EMPTY
                    .types(Types::ENCHANTMENT)
                    .abilities(&[Ability::rule_change(&RULE)])],
            )
        };
    };
}
static ONE_WHITE: ManaCost = mana("{W}");
static ONE_BLACK: ManaCost = mana("{B}");
ruling!(
    LESS_WHITE,
    "Test Less White",
    RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::LessMana(&ONE_WHITE))
);
ruling!(
    LESS_BLACK,
    "Test Less Black",
    RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::LessMana(&ONE_BLACK))
);
ruling!(
    TAX,
    "Test Color Tax",
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::More(1))
);
ruling!(
    WHITE_FOR_LIFE,
    "Test White For Life",
    RuleChange {
        players: Players::You,
        what: Governed::LifeForMana(White),
        when: When::AsUsual,
    }
);
ruling!(
    BLACK_FOR_LIFE,
    "Test Black For Life",
    RuleChange {
        players: Players::You,
        what: Governed::LifeForMana(Black),
        when: When::AsUsual,
    }
);

static CARDS: CardTable = CardTable::new(&[
    &WHITE,
    &BLUE,
    &BLACK,
    &RED,
    &GREEN,
    &OMEN,
    &SHRINE,
    &LESS_WHITE,
    &LESS_BLACK,
    &TAX,
    &WHITE_FOR_LIFE,
    &BLACK_FOR_LIFE,
]);
const DECK: &Decklist = &[
    (4, WHITE.name),
    (4, BLUE.name),
    (4, BLACK.name),
    (4, RED.name),
    (4, GREEN.name),
    (2, OMEN.name),
    (1, SHRINE.name),
    (1, LESS_WHITE.name),
    (1, LESS_BLACK.name),
    (1, TAX.name),
    (1, WHITE_FOR_LIFE.name),
    (1, BLACK_FOR_LIFE.name),
];

/// A game at its starting player's main phase, with `life` life, a land for each of `colors` and
/// the enchantments `rules`.
fn game(life: i16, colors: &[ManaColor], rules: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.s.board().set_life(g.me, life);
    for color in colors {
        g.give(g.me, LANDS[color.index()].name, Zone::Battlefield);
    }
    for rule in rules {
        g.give(g.me, rule.name, Zone::Battlefield);
    }
    g
}

/// The numbers of symbols that the open question offers to pay with life, or none if the spell or
/// ability was paid for without asking.
fn offered(g: &mut Game) -> Vec<Opt> {
    let d = g.current();
    if d.prompt.purpose != Purpose::PhyrexianCost {
        return Vec::new();
    }
    d.candidates.options().collect()
}

/// Casts the {W}{U}{B/P}{R}{G} spell, answering each question about life with the most it offers,
/// and returns the life left, or `None` if the spell can't be cast.
fn life_after_casting(life: i16, colors: &[ManaColor], rules: &[&CardDef]) -> Option<i16> {
    let mut g = game(life, colors, rules);
    let omen = g.give(g.me, OMEN.name, Zone::Hand);
    if !g.offers_cast(omen) {
        return None;
    }
    g.pick(cast(omen));
    while let Some(&most) = offered(&mut g).last() {
        g.pick(most);
    }
    assert_eq!(g.s.object(omen).zone(), Zone::Stack);
    Some(g.s.player(g.me).life())
}

#[test]
fn the_symbol_is_paid_with_its_mana_or_with_life() {
    for life in 0..=1u8 {
        let mut g = game(20, &[White, Blue, Black, Red, Green], &[]);
        let omen = g.give(g.me, OMEN.name, Zone::Hand);
        g.pick(cast(omen));
        assert_eq!(offered(&mut g), [Opt::Number(0), Opt::Number(1)]);
        g.pick(Opt::Number(life));
        assert_eq!(g.s.object(omen).zone(), Zone::Stack);
        assert_eq!(g.s.player(g.me).life(), 20 - 2 * i16::from(life));
    }
}

/// Four mana and 2 life pay for it where the black mana is what is missing. Life pays for no
/// symbol of another color.
#[test]
fn life_pays_for_the_black_symbol_alone() {
    let paid = |life, colors: &[ManaColor]| life_after_casting(life, colors, &[]);
    assert_eq!(paid(20, &[White, Blue, Red, Green]), Some(18));
    assert_eq!(paid(2, &[White, Blue, Red, Green]), Some(0));
    assert_eq!(paid(1, &[White, Blue, Red, Green]), None);
    assert_eq!(paid(1, &[White, Blue, Black, Red, Green]), Some(1));
    for missing in [White, Blue, Red, Green] {
        let colors: Vec<ManaColor> = ([White, Blue, Black, Red, Green].into_iter())
            .filter(|&color| color != missing)
            .collect();
        assert_eq!(paid(20, &colors), None, "without {missing:?}");
    }
}

/// {W} less leaves {U}{B/P}{R}{G}, whose black symbol life still pays. {B} less leaves nothing that
/// life pays for ([CR 118.7c]), and {1} more is a mana beside the life.
///
/// [CR 118.7c]: https://yawgatog.com/resources/magic-rules/#R1187c
#[test]
fn cost_changes_leave_the_color_of_the_symbol() {
    assert_eq!(
        life_after_casting(20, &[Blue, Red, Green], &[&LESS_WHITE]),
        Some(18)
    );
    assert_eq!(
        life_after_casting(20, &[Black, Red, Green], &[&LESS_WHITE]),
        None
    );
    assert_eq!(
        life_after_casting(1, &[White, Blue, Red, Green], &[&LESS_BLACK]),
        Some(1)
    );
    assert_eq!(
        life_after_casting(20, &[White, Red, Green], &[&LESS_BLACK]),
        None
    );
    assert_eq!(
        life_after_casting(20, &[White, Blue, Red, Green, Green], &[&TAX]),
        Some(18)
    );
    assert_eq!(
        life_after_casting(20, &[White, Blue, Red, Green], &[&TAX]),
        None
    );
}

/// "For each {W} in a cost, you may pay 2 life rather than pay that mana." pays for the white
/// symbol beside the Phyrexian one, and the same of {B} pays for the one black symbol once.
#[test]
fn a_rule_that_lets_life_pay_for_a_color_counts_that_color() {
    let three = &[Blue, Red, Green][..];
    assert_eq!(life_after_casting(20, three, &[&WHITE_FOR_LIFE]), Some(16));
    assert_eq!(life_after_casting(3, three, &[&WHITE_FOR_LIFE]), None);
    assert_eq!(life_after_casting(20, three, &[&BLACK_FOR_LIFE]), None);
    let four = &[White, Blue, Red, Green][..];
    assert_eq!(life_after_casting(20, four, &[&BLACK_FOR_LIFE]), Some(18));
}

#[test]
fn an_ability_with_another_color_in_its_cost_is_paid_the_same_way() {
    for (life, color, payable) in [(20, White, true), (1, White, false), (20, Black, false)] {
        let mut g = game(life, &[color], &[]);
        let shrine = g.give(g.me, SHRINE.name, Zone::Battlefield);
        let activate = Opt::Activate {
            slot: shrine,
            ability: ObjectAbility::own(0),
        };
        assert_eq!(
            index_of(&g.decide(), activate).is_some(),
            payable,
            "{color:?}"
        );
        if payable {
            g.pick(activate);
            assert_eq!(offered(&mut g), []);
            assert_eq!(g.s.player(g.me).life(), life - 2);
        }
    }
}
