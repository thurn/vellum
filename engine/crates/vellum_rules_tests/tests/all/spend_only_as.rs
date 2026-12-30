//! "You may spend white mana as though it were mana of any color. You may spend other mana only as
//! though it were colorless mana." (see CR 609.4b), for each kind of cost and of symbol.

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, CardDef, Colors, Cost, Face, Governed, Keywords, ManaColor, ManaCost, ManaSet,
    ObjectAbility, Players, RuleChange, Types, When, mana,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Payment, Profile};

const ARTIFACT: Face = Face::EMPTY.types(Types::ARTIFACT).cost(ManaCost::NONE);
const BEAR: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2);

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

const SOURCE: Face = Face::EMPTY.types(Types::LAND);

static DAWN: CardDef = card(
    "Test Dawn",
    &[
        ARTIFACT.abilities(&[Ability::rule_change(&rule(Governed::SpendOnlyAs {
            color: ManaColor::White,
        }))]),
    ],
);
static LATTICE: CardDef = card(
    "Test Lattice",
    &[ARTIFACT.abilities(&[Ability::rule_change(&rule(
        Governed::SpendAsAnyColorForAnything,
    ))])],
);
static WHITE: CardDef = card(
    "Test White",
    &[SOURCE.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])],
);
static RED: CardDef = card(
    "Test Red",
    &[SOURCE.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);
static PLAIN: CardDef = card(
    "Test Colorless",
    &[SOURCE.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);
static BLACK_GREEN: CardDef = card("Test {B}{G}", &[BEAR.cost(mana("{B}{G}"))]);
static ONE_RED: CardDef = card(
    "Test {1}{R}",
    &[BEAR.cost(mana("{1}{R}")).colors(Colors::RED)],
);
static STRICT: CardDef = card("Test {C}{R}", &[BEAR.cost(mana("{C}{R}"))]);
static HYBRID: CardDef = card("Test {R}{2/B}", &[BEAR.cost(mana("{R}{2/B}"))]);
static PAIR: CardDef = card("Test {U/R}", &[BEAR.cost(mana("{U/R}"))]);
static PHYREXIAN: CardDef = card("Test {R/P}", &[BEAR.cost(mana("{R/P}"))]);
static CONVOKE: CardDef = card(
    "Test Convoke",
    &[BEAR.cost(mana("{B}{B}")).keywords(Keywords::CONVOKE)],
);
static BLACK: CardDef = card(
    "Test Black",
    &[BEAR.cost(mana("{B}")).colors(Colors::BLACK)],
);
static DEVICE: CardDef = card(
    "Test Device",
    &[ARTIFACT.abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::mana(mana("{C}{G}"))).effect(&gain_life(you(), 1)),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DAWN,
    &LATTICE,
    &WHITE,
    &RED,
    &PLAIN,
    &BLACK_GREEN,
    &ONE_RED,
    &STRICT,
    &HYBRID,
    &PAIR,
    &PHYREXIAN,
    &CONVOKE,
    &BLACK,
    &DEVICE,
]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (2, DAWN.name),
    (2, LATTICE.name),
    (4, WHITE.name),
    (4, RED.name),
    (4, PLAIN.name),
    (2, BLACK_GREEN.name),
    (2, ONE_RED.name),
    (2, STRICT.name),
    (2, HYBRID.name),
    (2, PAIR.name),
    (2, PHYREXIAN.name),
    (2, CONVOKE.name),
    (4, BLACK.name),
    (2, DEVICE.name),
];

/// A game in which this player's Test Dawn is on the battlefield with these lands.
fn lit(lands: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, DAWN.name, Zone::Battlefield);
    for land in lands {
        g.give(g.me, land.name, Zone::Battlefield);
    }
    g
}

/// Whether this player, with these lands and Test Dawn, may cast the card, and if so whether it
/// enters once they have.
fn casts(lands: &[&CardDef], spell: &CardDef) -> bool {
    let mut g = lit(lands);
    let slot = g.give(g.me, spell.name, Zone::Hand);
    if !g.offers_cast(slot) {
        return false;
    }
    g.pick(cast(slot));
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    true
}

#[test]
fn only_white_mana_pays_a_colored_symbol() {
    assert!(casts(&[&WHITE, &WHITE], &BLACK_GREEN));
    assert!(!casts(&[&WHITE, &RED], &BLACK_GREEN));
    assert!(casts(&[&WHITE, &RED], &ONE_RED));
    assert!(casts(&[&WHITE, &WHITE], &ONE_RED));
    assert!(!casts(&[&RED, &RED], &ONE_RED));
    assert!(!casts(&[&PLAIN, &RED], &ONE_RED));
}

#[test]
fn all_mana_but_white_pays_a_colorless_symbol() {
    assert!(casts(&[&WHITE, &RED], &STRICT));
    assert!(casts(&[&WHITE, &PLAIN], &STRICT));
    assert!(!casts(&[&WHITE, &WHITE], &STRICT));
    assert!(!casts(&[&RED, &PLAIN], &STRICT));
}

#[test]
fn hybrid_symbols_take_white_mana_or_two_of_any() {
    assert!(casts(&[&WHITE, &WHITE], &HYBRID));
    assert!(casts(&[&WHITE, &RED, &PLAIN], &HYBRID));
    assert!(!casts(&[&WHITE, &RED], &HYBRID));
    assert!(!casts(&[&RED, &RED, &RED], &HYBRID));
    assert!(casts(&[&WHITE], &PAIR) && !casts(&[&RED], &PAIR));
}

#[test]
fn a_phyrexian_symbol_takes_white_mana_or_life() {
    for (land, life) in [(&WHITE, 20), (&RED, 18)] {
        let mut g = lit(&[land]);
        let slot = g.give(g.me, PHYREXIAN.name, Zone::Hand);
        g.pick(cast(slot));
        if life == 20 {
            g.pick(Opt::Number(0));
        }
        assert_eq!(g.s.player(g.me).life(), life);
        assert_eq!(g.s.object(slot).zone(), Zone::Stack);
    }
}

/// Test Dawn's controller spends no more under a rule that lets them spend mana of any color, and
/// the other player spends mana as usual.
#[test]
fn it_limits_another_permission_and_its_controller_alone() {
    let mut g = lit(&[&RED, &RED]);
    g.give(g.me, LATTICE.name, Zone::Battlefield);
    let mine = g.give(g.me, BLACK_GREEN.name, Zone::Hand);
    assert!(!g.offers_cast(mine));
    for _ in 0..2 {
        g.give(g.them, RED.name, Zone::Battlefield);
    }
    let theirs = g.give(g.them, ONE_RED.name, Zone::Hand);
    let strict = g.give(g.them, STRICT.name, Zone::Hand);
    g.main(g.them);
    assert!(g.offers_cast(theirs) && !g.offers_cast(strict));
}

fn activate(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

#[test]
fn an_activation_cost_is_paid_the_same_way() {
    for (lands, able) in [
        (&[&WHITE, &RED] as &[&CardDef], [true, true]),
        (&[&WHITE, &WHITE], [true, false]),
        (&[&RED, &PLAIN], [false, false]),
    ] {
        for index in 0..2u8 {
            let mut g = lit(lands);
            let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
            // Something else to do, so that priority is a decision.
            g.give(g.me, LAND.name, Zone::Hand);
            g.main(g.me);
            let option = activate(device, index);
            let offered = index_of(&g.current(), option).is_some();
            assert_eq!(offered, able[usize::from(index)], "{index}");
            if offered {
                g.pick(option);
                g.pass_both();
                assert_eq!(g.s.player(g.me).life(), 21);
            }
        }
    }
}

/// One mana at a time, red mana pays the {C} and white mana the {G}, in either order.
#[test]
fn a_manual_payment_takes_each_mana_for_what_it_pays() {
    for first in [ManaColor::Red, ManaColor::White] {
        let mut g = lit(&[]);
        g.s.set_profile(Profile {
            payment: Payment::Manual,
            ..Profile::EXACT
        });
        let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
        for color in [ManaColor::White, ManaColor::Red] {
            let _ = g.s.add_mana(g.me, None, color, 1).unwrap();
        }
        g.pick(activate(device, 1));
        g.pick(Opt::Pool(first));
        if g.s.player(g.me).mana()[ManaColor::White] + g.s.player(g.me).mana()[ManaColor::Red] > 0 {
            let second = if first == ManaColor::Red {
                ManaColor::White
            } else {
                ManaColor::Red
            };
            g.pick(Opt::Pool(second));
        }
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), 21, "{first:?}");
    }
}

/// A creature pays a colored symbol of its own color, and mana pays the other only if it is white.
#[test]
fn convoke_pays_symbols_by_the_creatures_colors() {
    for (land, able) in [(&WHITE, true), (&RED, false)] {
        let mut g = lit(&[land]);
        g.give(g.me, BLACK.name, Zone::Battlefield);
        let slot = g.give(g.me, CONVOKE.name, Zone::Hand);
        assert_eq!(g.offers_cast(slot), able);
    }
    let mut g = lit(&[&WHITE]);
    g.give(g.me, ONE_RED.name, Zone::Battlefield);
    let slot = g.give(g.me, CONVOKE.name, Zone::Hand);
    assert!(!g.offers_cast(slot), "a red creature pays no {{B}}");
}
