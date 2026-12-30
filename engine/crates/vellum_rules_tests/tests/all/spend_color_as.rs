//! "You may spend white mana as though it were red mana" (see CR 609.4b), for each kind of cost and of
//! symbol.

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, if_then, if_you_do, may_pay, sequence, you};
use vellum_card::{
    Ability, AlsoPays, CardDef, Colors, Cost, Effect, Face, Filter, Governed, Keywords, ManaColor,
    ManaCost, ManaRestriction, ManaSet, ObjectAbility, Players, RuleChange, Types, When, ZoneSet,
    mana,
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

static GLASSES: CardDef = card(
    "Test Glasses",
    &[
        ARTIFACT.abilities(&[Ability::rule_change(&rule(Governed::SpendColorAsColor {
            from: ManaColor::White,
            to: ManaColor::Red,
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
static GREEN: CardDef = card(
    "Test Green",
    &[SOURCE.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);
/// "{T}: Add {W}. Spend this mana only to cast creature spells."
static WHITE_FOR_CREATURES: CardDef = card(
    "Test White For Creatures",
    &[SOURCE.abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])],
);
static PLAIN: CardDef = card(
    "Test Colorless",
    &[SOURCE.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);
static TWO_RED: CardDef = card("Test {R}{R}", &[BEAR.cost(mana("{R}{R}"))]);
static RED_GREEN: CardDef = card("Test {R/G}{R/G}", &[BEAR.cost(mana("{R/G}{R/G}"))]);
static FREE: CardDef = card("Test {0}", &[BEAR.cost(mana("{0}"))]);
static ONE_RED: CardDef = card(
    "Test {1}{R}",
    &[BEAR.cost(mana("{1}{R}")).colors(Colors::RED)],
);
static STRICT: CardDef = card("Test {C}{R}", &[BEAR.cost(mana("{C}{R}"))]);
static HYBRID: CardDef = card("Test {R}{2/R}", &[BEAR.cost(mana("{R}{2/R}"))]);
static PAIR: CardDef = card("Test {U/R}", &[BEAR.cost(mana("{U/R}"))]);
static PHYREXIAN: CardDef = card("Test {R/P}", &[BEAR.cost(mana("{R/P}"))]);
static CONVOKE: CardDef = card(
    "Test Convoke",
    &[BEAR.cost(mana("{R}{R/G}")).keywords(Keywords::CONVOKE)],
);
static BLACK: CardDef = card(
    "Test Black",
    &[BEAR.cost(mana("{B}")).colors(Colors::BLACK)],
);
static DEVICE: CardDef = card(
    "Test Device",
    &[ARTIFACT.abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::mana(mana("{1}{R/G}"))).effect(&gain_life(you(), 1)),
    ])],
);

/// "You may pay {R}. If you do, you gain 1 life."
static ASKS_RED: CardDef = card("Test Asks {R}", &[SPELL.abilities(&[asks(&RED_COST)])]);
/// "You may pay {R/G}. If you do, you gain 1 life."
static ASKS_PAIR: CardDef = card("Test Asks {R/G}", &[SPELL.abilities(&[asks(&PAIR_COST)])]);
const SPELL: Face = Face::EMPTY.types(Types::SORCERY).cost(ManaCost::NONE);
static RED_COST: Effect = sequence(&[
    may_pay(you(), mana("{R}")),
    if_then(if_you_do(), &gain_life(you(), 1)),
]);
static PAIR_COST: Effect = sequence(&[
    may_pay(you(), mana("{R/G}")),
    if_then(if_you_do(), &gain_life(you(), 1)),
]);

const fn asks(effect: &'static Effect) -> Ability {
    Ability::spell().effect(effect)
}

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GLASSES,
    &LATTICE,
    &WHITE,
    &WHITE_FOR_CREATURES,
    &RED,
    &PLAIN,
    &TWO_RED,
    &RED_GREEN,
    &FREE,
    &ONE_RED,
    &STRICT,
    &HYBRID,
    &PAIR,
    &PHYREXIAN,
    &CONVOKE,
    &BLACK,
    &DEVICE,
    &ASKS_RED,
    &ASKS_PAIR,
    &GREEN,
]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (2, GLASSES.name),
    (2, LATTICE.name),
    (4, WHITE.name),
    (4, WHITE_FOR_CREATURES.name),
    (4, RED.name),
    (4, PLAIN.name),
    (2, TWO_RED.name),
    (2, RED_GREEN.name),
    (2, FREE.name),
    (2, ONE_RED.name),
    (2, STRICT.name),
    (2, HYBRID.name),
    (2, PAIR.name),
    (2, PHYREXIAN.name),
    (2, CONVOKE.name),
    (4, BLACK.name),
    (2, DEVICE.name),
    (2, ASKS_RED.name),
    (2, ASKS_PAIR.name),
    (2, GREEN.name),
];

/// A game in which this player's Test Glasses is on the battlefield with these lands.
fn lit(lands: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, GLASSES.name, Zone::Battlefield);
    for land in lands {
        g.give(g.me, land.name, Zone::Battlefield);
    }
    g
}

/// Whether this player, with these lands and Test Glasses, may cast the card, and if so whether it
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
fn white_mana_pays_red_symbols_and_no_others() {
    assert!(casts(&[&WHITE, &WHITE], &TWO_RED));
    assert!(casts(&[&WHITE, &RED], &TWO_RED));
    assert!(casts(&[&RED, &RED], &TWO_RED));
    assert!(!casts(&[&WHITE, &PLAIN], &TWO_RED));
    assert!(casts(&[&WHITE, &WHITE], &ONE_RED));
    assert!(casts(&[&PLAIN, &WHITE], &STRICT));
    assert!(!casts(&[&WHITE, &WHITE], &STRICT));
    assert!(!casts(&[&WHITE], &BLACK));
    assert!(casts(&[], &FREE));
}

/// `{R/G}` and `{2/R}` beside white mana are more than one cost, each of which will do.
#[test]
fn white_mana_pays_a_hybrid_symbol_that_red_mana_does() {
    assert!(casts(&[&WHITE, &WHITE], &RED_GREEN));
    assert!(casts(&[&WHITE, &RED], &RED_GREEN));
    assert!(!casts(&[&WHITE, &PLAIN], &RED_GREEN));
    assert!(casts(&[&WHITE], &PAIR));
    assert!(casts(&[&WHITE, &WHITE], &HYBRID));
    assert!(casts(&[&RED, &WHITE], &HYBRID));
    assert!(casts(&[&PLAIN, &PLAIN, &WHITE], &HYBRID));
    assert!(!casts(&[&PLAIN, &WHITE], &HYBRID));
}

#[test]
fn a_phyrexian_symbol_takes_white_mana_or_life() {
    for (land, life) in [(&WHITE, 20), (&PLAIN, 18)] {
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

/// The payment spends red mana where red mana does it, whichever land came first.
#[test]
fn white_mana_is_spent_as_red_mana_only_where_it_must_be() {
    for lands in [[&WHITE, &RED], [&RED, &WHITE]] {
        let mut g = lit(&lands);
        let battlefield = |g: &Game, name: &str| {
            (g.s.battlefield().iter().copied())
                .find(|&slot| g.s.definition_name(&g.t, slot) == name)
                .unwrap()
        };
        let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
        g.pick(activate(device, 0));
        assert!(g.s.object(battlefield(&g, RED.name)).is_tapped());
        assert!(!g.s.object(battlefield(&g, WHITE.name)).is_tapped());
    }
}

/// The other player spends mana as usual, and a rule that lets this player spend mana of any color
/// allows more.
#[test]
fn it_is_for_its_controller_and_beside_other_permissions() {
    let mut g = lit(&[&PLAIN, &PLAIN]);
    g.give(g.me, LATTICE.name, Zone::Battlefield);
    let mine = g.give(g.me, TWO_RED.name, Zone::Hand);
    assert!(g.offers_cast(mine));
    for _ in 0..2 {
        g.give(g.them, WHITE.name, Zone::Battlefield);
    }
    let theirs = g.give(g.them, ONE_RED.name, Zone::Hand);
    g.main(g.them);
    assert!(!g.offers_cast(theirs));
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
        (&[&WHITE] as &[&CardDef], [true, false]),
        (&[&WHITE, &PLAIN], [true, true]),
        (&[&PLAIN, &PLAIN], [false, false]),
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

/// Mana the player made already is theirs to spend, though it needs the permission.
#[test]
fn a_manual_payment_takes_white_mana_for_a_red_symbol() {
    let mut g = lit(&[]);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
    for color in [ManaColor::White, ManaColor::Red] {
        let _ = g.s.add_mana(g.me, None, color, 1).unwrap();
    }
    g.pick(activate(device, 0));
    g.pick(Opt::Pool(ManaColor::White));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 1);
}

/// A creature pays a symbol of its own color ({R} and {R/G} here), and white mana pays the other.
#[test]
fn white_mana_pays_beside_creatures_that_convoke() {
    for (land, able) in [(&WHITE, true), (&PLAIN, false)] {
        let mut g = lit(&[land]);
        g.give(g.me, ONE_RED.name, Zone::Battlefield);
        let slot = g.give(g.me, CONVOKE.name, Zone::Hand);
        assert_eq!(g.offers_cast(slot), able);
        if able {
            g.pick(cast(slot));
            while g.current().kind != crate::facade::DecisionKind::Priority {
                g.choose(crate::facade::Choice(0));
            }
            g.pass_both();
            assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
        }
    }
    let mut g = lit(&[&WHITE]);
    g.give(g.me, BLACK.name, Zone::Battlefield);
    let slot = g.give(g.me, CONVOKE.name, Zone::Hand);
    assert!(!g.offers_cast(slot), "a black creature pays neither symbol");
}

#[test]
fn restricted_white_mana_pays_a_hybrid_symbol_too() {
    let two = [&WHITE_FOR_CREATURES, &WHITE_FOR_CREATURES];
    assert!(casts(&two, &RED_GREEN));
    assert!(casts(&two, &TWO_RED));
}

/// Beside red mana that pays `{R/G}` by itself, white mana may still be the mana a player spends.
#[test]
fn a_player_may_spend_white_mana_though_red_mana_would_do() {
    let mut g = lit(&[&RED]);
    let _ = g.s.add_mana(g.me, None, ManaColor::White, 1).unwrap();
    let slot = g.give(g.me, PAIR.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    assert_eq!(g.s.player(g.me).mana()[ManaColor::White], 0);

    let mut g = lit(&[]);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    let _ = g.s.add_mana(g.me, None, ManaColor::White, 1).unwrap();
    let _ = g.s.add_mana(g.me, None, ManaColor::Red, 1).unwrap();
    let slot = g.give(g.me, PAIR.name, Zone::Hand);
    g.pick(cast(slot));
    g.pick(Opt::Pool(ManaColor::White));
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 1);
}

/// Whether the land `name` is tapped.
fn tapped(g: &Game, name: &str) -> bool {
    (g.s.battlefield().iter())
        .any(|&slot| g.s.definition_name(&g.t, slot) == name && g.s.object(slot).is_tapped())
}

/// This player casts `spell`, whose effect asks for mana, and pays it.
fn pay_as_asked(g: &mut Game, spell: &CardDef) {
    let slot = g.give(g.me, spell.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    while g.current().kind != crate::facade::DecisionKind::Priority {
        let d = g.current();
        let yes = index_of(&d, Opt::Yes).unwrap_or(crate::facade::Choice(0));
        g.choose(yes);
    }
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// Mana of another color that the player has already says nothing about which land pays for {R}.
#[test]
fn red_mana_is_spent_first_beside_unspent_green_mana() {
    for lands in [[&WHITE, &RED], [&RED, &WHITE]] {
        let mut g = lit(&lands);
        let _ = g.s.add_mana(g.me, None, ManaColor::Green, 1).unwrap();
        let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
        g.pick(activate(device, 0));
        assert!(tapped(&g, RED.name) && !tapped(&g, WHITE.name));

        let mut g = lit(&lands);
        let _ = g.s.add_mana(g.me, None, ManaColor::Green, 1).unwrap();
        pay_as_asked(&mut g, &ASKS_RED);
        assert!(tapped(&g, RED.name) && !tapped(&g, WHITE.name));
    }
}

/// A resolving effect asks for {R/G}. Unspent white mana pays for it, and no land is tapped.
#[test]
fn unspent_white_mana_pays_a_hybrid_cost_during_a_resolution() {
    let mut g = lit(&[&GREEN]);
    let _ = g.s.add_mana(g.me, None, ManaColor::White, 1).unwrap();
    pay_as_asked(&mut g, &ASKS_PAIR);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::White], 0);
    assert!(!tapped(&g, GREEN.name));
}
