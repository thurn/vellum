//! Mana of any type for some spells ([`vellum_card::Governed::SpendAnyTypeToCast`], see CR 609.4b),
//! mana as though it were mana of any color ([`vellum_card::Governed::SpendAsAnyColorToCast`])
//! and a permission to play exiled cards that a filter accepts
//! ([`vellum_card::Governed::PlayFromExile`]).

use vellum_card::{Governed, RuleChange, When};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, CardDef, Colors, Condition, Face, Keywords, ManaCost, Players, Types, mana,
};
use crate::facade::casting::castable_from_exile;
use crate::facade::filter::Filter;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// "You can spend mana of any type to cast creature spells."
static KEEPER: CardDef = vellum_card::card(
    "Test Zookeeper",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAnyTypeToCast(Filter::Types(Types::CREATURE)),
            when: When::AsUsual,
        })])],
);

/// "You may spend mana as though it were mana of any color to cast creature spells."
static PAINTER: CardDef = vellum_card::card(
    "Test Painter",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAsAnyColorToCast(Filter::Types(Types::CREATURE)),
            when: When::AsUsual,
        })])],
);

/// "During your turn, you may play cards you don't own from exile, and mana of any type can be
/// spent to cast those spells."
static THIEF: CardDef = vellum_card::card(
    "Test Thief",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromExile {
                cards: Filter::Not(&Filter::Owned(&Players::You)),
                any_mana: true,
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::TurnOf(Players::You))])],
);

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
};

static COLORLESS: CardDef = vellum_card::card(
    "Test Colorless Creature",
    &[Face {
        cost: mana("{C}{G}"),
        ..CREATURE
    }],
);
static HYBRID: CardDef = vellum_card::card(
    "Test Hybrid Creature",
    &[Face {
        cost: mana("{G}{U/B}"),
        ..CREATURE
    }],
);
static PHYREXIAN: CardDef = vellum_card::card(
    "Test Phyrexian Creature",
    &[Face {
        cost: mana("{G}{G/P}"),
        ..CREATURE
    }],
);
static INSTANT: CardDef = vellum_card::card(
    "Test Green Instant",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()])],
);

static BLUE: CardDef = vellum_card::card(
    "Test Blue Creature",
    &[Face {
        cost: mana("{U}"),
        colors: Colors::BLUE,
        ..CREATURE
    }],
);
static CONVOKER: CardDef = vellum_card::card(
    "Test Convoking Creature",
    &[Face {
        cost: mana("{1}{G}"),
        keywords: Keywords::CONVOKE,
        ..CREATURE
    }],
);
static PHYREXIAN_CONVOKER: CardDef = vellum_card::card(
    "Test Phyrexian Convoking Creature",
    &[Face {
        cost: mana("{1}{G/P}"),
        keywords: Keywords::CONVOKE,
        ..CREATURE
    }],
);
static DELVER: CardDef = vellum_card::card(
    "Test Delving Creature",
    &[Face {
        cost: mana("{2}{G}"),
        keywords: Keywords::DELVE,
        ..CREATURE
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &KEEPER,
    &PAINTER,
    &THIEF,
    &COLORLESS,
    &HYBRID,
    &PHYREXIAN,
    &INSTANT,
    &BLUE,
    &CONVOKER,
    &PHYREXIAN_CONVOKER,
    &DELVER,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, KEEPER.name),
    (4, PAINTER.name),
    (4, HYBRID.name),
    (4, THIEF.name),
    (4, COLORLESS.name),
    (4, PHYREXIAN.name),
    (4, INSTANT.name),
    (4, BLUE.name),
    (4, CONVOKER.name),
    (4, PHYREXIAN_CONVOKER.name),
    (4, DELVER.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

/// White mana pays {C} and {G} of a creature spell and nothing of an instant.
#[test]
fn any_mana_pays_the_symbols_of_creature_spells_alone() {
    for permitted in [false, true] {
        let mut g = game();
        let me = g.me;
        g.give(me, LAND.name, Zone::Battlefield);
        g.give(me, LAND.name, Zone::Battlefield);
        if permitted {
            g.give(me, KEEPER.name, Zone::Battlefield);
        }
        let creature = g.give(me, COLORLESS.name, Zone::Hand);
        let instant = g.give(me, INSTANT.name, Zone::Hand);
        assert!(!g.offers_cast(instant));
        assert_eq!(g.offers_cast(creature), permitted);
        if permitted {
            g.pick(cast(creature));
            g.pass_both();
            assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
        }
    }
}

/// White mana spent as though it were mana of any color pays {G} and {U/B} of a creature spell, for
/// its controller alone. It pays neither {C} (see CR 107.4c) nor the symbols of an instant.
#[test]
fn mana_of_any_color_pays_every_symbol_but_colorless() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    for player in [me, them] {
        g.give(player, LAND.name, Zone::Battlefield);
        g.give(player, LAND.name, Zone::Battlefield);
    }
    let hybrid = g.give(me, HYBRID.name, Zone::Hand);
    let theirs = g.give(them, HYBRID.name, Zone::Hand);
    let colorless = g.give(me, COLORLESS.name, Zone::Hand);
    let instant = g.give(me, INSTANT.name, Zone::Hand);
    assert!(!g.offers_cast(hybrid));
    g.give(me, PAINTER.name, Zone::Battlefield);
    assert!(g.offers_cast(hybrid));
    assert!(!g.offers_cast(colorless));
    assert!(!g.offers_cast(instant));
    g.pick(cast(hybrid));
    g.pass_both();
    assert_eq!(g.s.object(hybrid).zone(), Zone::Battlefield);
    g.main(them);
    assert!(!g.offers_cast(theirs));
}

/// With one land the Phyrexian symbol is still paid with life, and the other with any mana.
#[test]
fn a_phyrexian_symbol_is_still_paid_with_life() {
    let mut g = game();
    let me = g.me;
    g.give(me, LAND.name, Zone::Battlefield);
    g.give(me, KEEPER.name, Zone::Battlefield);
    let creature = g.give(me, PHYREXIAN.name, Zone::Hand);
    let life = g.s.player(me).life();
    assert!(g.offers_cast(creature));
    g.pick(cast(creature));
    g.pass_both();
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(me).life(), life - 2);
}

/// The permission covers another player's cards, lands among them, in its controller's turn, and
/// lets no other player play them.
#[test]
fn exiled_cards_of_others_are_played_in_your_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, THIEF.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let theirs = g.give(them, INSTANT.name, Zone::Exile);
    let land = g.give(them, LAND.name, Zone::Exile);
    let mine = g.give(me, INSTANT.name, Zone::Exile);
    assert!(g.offers_cast(theirs));
    assert!(!g.offers_cast(mine));
    let shown = castable_from_exile(&g.s, &g.t, me);
    assert!(shown.contains(theirs) && shown.contains(land) && !shown.contains(mine));
    assert!(castable_from_exile(&g.s, &g.t, them).is_empty());
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.controller(land), me);
    assert_eq!(g.s.player(me).lands_played(), 1);

    g.main(them);
    g.current();
    assert!(castable_from_exile(&g.s, &g.t, me).is_empty());
}

/// How many permanents called `name` are tapped.
fn tapped(g: &Game, name: &str) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == name && g.s.object(slot).is_tapped())
        .count()
}

/// Answers each question of a payment with its last answer until `spell` is on the stack and paid.
fn pay_with_objects(g: &mut Game) {
    for _ in 0..8 {
        let d = g.current();
        if d.kind != DecisionKind::ManaPayment {
            return;
        }
        let last = u16::try_from(d.len() - 1).expect("few answers");
        g.choose(crate::facade::Choice(last));
    }
    panic!("a payment that never ends");
}

/// "Mana of any type can be spent" is about mana: blue creatures pay the {1} of a {1}{G} spell with
/// convoke and never its {G}, which any land then pays.
#[test]
fn creatures_convoke_only_their_colors_though_any_mana_pays() {
    for permission in [KEEPER.name, PAINTER.name] {
        let mut g = game();
        let me = g.me;
        g.give(me, permission, Zone::Battlefield);
        for _ in 0..3 {
            g.give(me, BLUE.name, Zone::Battlefield);
        }
        let spell = g.give(me, CONVOKER.name, Zone::Hand);
        assert!(!g.offers_cast(spell), "{permission}");
        g.give(me, LAND.name, Zone::Battlefield);
        assert!(g.offers_cast(spell), "{permission}");
        g.pick(cast(spell));
        pay_with_objects(&mut g);
        assert_eq!((tapped(&g, BLUE.name), tapped(&g, LAND.name)), (1, 1));
        g.pass_both();
        assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    }
}

/// The same of a card cast from exile under a permanent's permission.
#[test]
fn creatures_convoke_only_their_colors_for_a_card_of_another_player() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, THIEF.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(me, BLUE.name, Zone::Battlefield);
    }
    let spell = g.give(them, CONVOKER.name, Zone::Exile);
    assert!(!g.offers_cast(spell));
    g.give(me, LAND.name, Zone::Battlefield);
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    pay_with_objects(&mut g);
    assert_eq!((tapped(&g, BLUE.name), tapped(&g, LAND.name)), (1, 1));
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
}

/// Cards exiled for delve pay the {2} of a {2}{G} spell and never its {G}.
#[test]
fn delve_pays_no_colored_symbol_though_any_mana_does() {
    let mut g = game();
    let me = g.me;
    g.give(me, KEEPER.name, Zone::Battlefield);
    for _ in 0..4 {
        g.give(me, INSTANT.name, Zone::Graveyard);
    }
    let spell = g.give(me, DELVER.name, Zone::Hand);
    assert!(!g.offers_cast(spell));
    g.give(me, LAND.name, Zone::Battlefield);
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    pay_with_objects(&mut g);
    assert_eq!(g.s.graveyard(me).len(), 2);
    assert_eq!(tapped(&g, LAND.name), 1);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
}

/// A blue creature pays the {1} of a {1}{G/P} spell, and 2 life the rest.
#[test]
fn convoke_and_life_pay_for_a_spell_that_any_mana_may_pay_for() {
    let mut g = game();
    let me = g.me;
    g.give(me, KEEPER.name, Zone::Battlefield);
    let spell = g.give(me, PHYREXIAN_CONVOKER.name, Zone::Hand);
    assert!(!g.offers_cast(spell));
    for _ in 0..2 {
        g.give(me, BLUE.name, Zone::Battlefield);
    }
    let life = g.s.player(me).life();
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    pay_with_objects(&mut g);
    assert_eq!(tapped(&g, BLUE.name), 1);
    assert_eq!(g.s.player(me).life(), life - 2);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
}
