//! "Until end of turn, spells and abilities you control that would add colored mana instead add that much
//! white mana. Until end of turn, you may spend white mana as though it were mana of any color."
//! ([`ManaChange::ColoredBecomes`], [`Governed::SpendColorAsColor`] of each other color): for what each
//! kind of spell and ability adds, and for the payments that count on it.

use vellum_card::prelude::*;
use vellum_card::{Added, ManaChange, Tapped};

use super::cast::{Game, cast, index_of};
use crate::facade::ids::{Seat, Slot};
use crate::facade::{CardTable, Decklist, Opt, Payment, PlayerSet, Profile};

const fn white_as(to: ManaColor) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::SpendColorAsColor {
            from: ManaColor::White,
            to,
        },
        when: When::AsUsual,
    }
}

const fn sorcery(cost: ManaCost, effect: &'static [Ability]) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        has_mana_cost: true,
        abilities: effect,
        ..Face::EMPTY
    }
}

static BECOMES_WHITE: ManaChange = ManaChange::ColoredBecomes(ManaColor::White);
static DAWN: CardDef = card(
    "Test Dawn",
    &[sorcery(
        ManaCost::NONE,
        &[Ability::spell().effect(&sequence(&[
            change_mana(&BECOMES_WHITE, Duration::EndOfTurn),
            change_rule(&const { white_as(ManaColor::Blue) }, Duration::EndOfTurn),
            change_rule(&const { white_as(ManaColor::Black) }, Duration::EndOfTurn),
            change_rule(&const { white_as(ManaColor::Red) }, Duration::EndOfTurn),
            change_rule(&const { white_as(ManaColor::Green) }, Duration::EndOfTurn),
        ]))],
    )],
);
/// The first sentence alone.
static HALF_DAWN: CardDef = card(
    "Test Half Dawn",
    &[sorcery(
        ManaCost::NONE,
        &[Ability::spell().effect(&change_mana(&BECOMES_WHITE, Duration::EndOfTurn))],
    )],
);
/// "Add {B}{B}{B}."
static RITUAL: CardDef = card(
    "Test Ritual",
    &[sorcery(
        ManaCost::NONE,
        &[Ability::spell().effect(&add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(3)))],
    )],
);
static LAKE: CardDef = card(
    "Test Lake",
    &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::BASIC)
        .subtypes(Subtypes::of(&[Subtype::Island]))],
);
/// "{T}: Add {C}{G}."
static MIXED: CardDef = card(
    "Test Mixed",
    &[Face::EMPTY.types(Types::LAND).abilities(&[Ability::mana_of(
        Cost::TAP,
        &[
            Term::of(ManaColor::Colorless, 1),
            Term::of(ManaColor::Green, 1),
        ],
    )])],
);
/// "Sacrifice this artifact: Add {R}{R}."
static SPARK: CardDef = card(
    "Test Spark",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::of(ManaColor::Red, 2),
        )])],
);
/// "Exile this card from your hand: Add {R}."
static GUIDE: CardDef = card(
    "Test Guide",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::Exile)]),
            ManaSet::one(ManaColor::Red),
        )
        .in_hand()])],
);
/// "Whenever a player taps a land for mana, that player adds an additional {G}."
static BLOOM: CardDef = card(
    "Test Bloom",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::A(Filter::Types(Types::LAND)),
            added: Added::Of(ManaSet::one(ManaColor::Green)),
            produced: None,
        })])],
);
static MOUNTAIN: CardDef = card(
    "Test Mountain",
    &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::BASIC)
        .subtypes(Subtypes::of(&[Subtype::Mountain]))],
);
/// "Whenever a player taps a land for mana, that player adds one mana of any type that land
/// produced."
static FLARE: CardDef = card(
    "Test Flare",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::A(Filter::Types(Types::LAND)),
            added: Added::TypeProduced,
            produced: None,
        })])],
);
/// "Whenever a land is tapped for {R}, its controller adds an additional {R}."
static GAUNTLET: CardDef = card(
    "Test Gauntlet",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::ForItsController(Filter::Types(Types::LAND)),
            added: Added::Of(ManaSet::one(ManaColor::Red)),
            produced: Some(ManaColor::Red),
        })])],
);
static FLASH: CardDef = card(
    "Test Flash {W}{U}",
    &[Face {
        types: Types::INSTANT,
        cost: mana("{W}{U}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "{T}: Add one mana of any type that a land you control could produce."
static POOL: CardDef = card(
    "Test Pool",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(
            Cost::TAP,
            &[Term::could_produce(
                &const { Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]) },
            )],
        )])],
);
static MANY: CardDef = card("Test {U}{B}{R}{G}", &[sorcery(mana("{U}{B}{R}{G}"), &[])]);
static RED_RED: CardDef = card("Test {R}{R}", &[sorcery(mana("{R}{R}"), &[])]);
static COLORLESS: CardDef = card("Test {C}", &[sorcery(mana("{C}"), &[])]);
static BLUE: CardDef = card("Test {U}", &[sorcery(mana("{U}"), &[])]);
static WHITE: CardDef = card("Test {W}{W}", &[sorcery(mana("{W}{W}"), &[])]);

static CARDS: CardTable = CardTable::new(&[
    &DAWN, &HALF_DAWN, &RITUAL, &LAKE, &MIXED, &SPARK, &GUIDE, &BLOOM, &POOL, &MANY, &RED_RED,
    &COLORLESS, &BLUE, &WHITE, &MOUNTAIN, &FLARE, &GAUNTLET, &FLASH,
]);
const DECK: &Decklist = &[
    (4, DAWN.name),
    (4, HALF_DAWN.name),
    (4, RITUAL.name),
    (12, LAKE.name),
    (4, MIXED.name),
    (4, SPARK.name),
    (4, GUIDE.name),
    (4, BLOOM.name),
    (4, POOL.name),
    (4, MANY.name),
    (4, RED_RED.name),
    (4, COLORLESS.name),
    (4, BLUE.name),
    (4, WHITE.name),
    (4, MOUNTAIN.name),
    (4, FLARE.name),
    (4, GAUNTLET.name),
    (4, FLASH.name),
];

/// A game in which both players activate their own mana abilities whenever they like.
fn by_hand() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        taps_mana: PlayerSet::only(g.me).union(PlayerSet::only(g.them)),
        ..Profile::EXACT
    });
    g
}

fn resolve(g: &mut Game, player: Seat, name: &str) {
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

/// Activates the one mana ability of the object in `slot` that priority offers.
fn activate(g: &mut Game, slot: Slot) {
    let d = g.current();
    let of: Vec<Opt> = (d.candidates.options())
        .filter(|option| {
            matches!(*option, Opt::Mana { slot: at, .. } | Opt::Activate { slot: at, .. } if at == slot)
        })
        .collect();
    let [one] = of[..] else {
        panic!("one ability among {of:?} of {d:?}");
    };
    let choice = index_of(&d, one).expect("an option of the decision");
    g.choose(choice);
}

fn pool(g: &Game, player: Seat) -> [u8; 6] {
    g.s.player(player).mana().amounts()
}

#[test]
fn every_kind_of_ability_adds_white_mana() {
    // What adds the mana, from where, and how much of it is white and colorless.
    for (name, zone, white, colorless) in [
        (LAKE.name, Zone::Battlefield, 1, 0),
        (MIXED.name, Zone::Battlefield, 1, 1),
        (SPARK.name, Zone::Battlefield, 2, 0),
        (GUIDE.name, Zone::Hand, 1, 0),
    ] {
        let mut g = by_hand();
        let me = g.me;
        let source = g.give(me, name, zone);
        resolve(&mut g, me, HALF_DAWN.name);
        activate(&mut g, source);
        assert_eq!(pool(&g, me), [white, 0, 0, 0, 0, colorless], "{name}");
    }
}

#[test]
fn a_spell_adds_white_mana() {
    let mut g = by_hand();
    let me = g.me;
    resolve(&mut g, me, HALF_DAWN.name);
    resolve(&mut g, me, RITUAL.name);
    assert_eq!(pool(&g, me), [3, 0, 0, 0, 0, 0]);
}

#[test]
fn a_triggered_mana_ability_is_of_the_player_who_controls_it() {
    // Mine adds white mana, whoever taps the land, and theirs adds green mana.
    for (mine, mine_adds, theirs_adds) in [
        (true, [2, 0, 0, 0, 0, 0], [1, 1, 0, 0, 0, 0]),
        (false, [1, 0, 0, 0, 1, 0], [0, 1, 0, 0, 1, 0]),
    ] {
        let mut g = by_hand();
        let (me, them) = (g.me, g.them);
        g.give(if mine { me } else { them }, BLOOM.name, Zone::Battlefield);
        let [lake, other] = [me, them].map(|player| g.give(player, LAKE.name, Zone::Battlefield));
        resolve(&mut g, me, HALF_DAWN.name);
        activate(&mut g, lake);
        assert_eq!(pool(&g, me), mine_adds, "my land, my Bloom: {mine}");
        let pass = index_of(&g.current(), Opt::Pass).expect("priority may be passed");
        g.choose(pass);
        activate(&mut g, other);
        assert_eq!(pool(&g, them), theirs_adds, "their land, my Bloom: {mine}");
    }
}

#[test]
fn mana_of_a_type_their_land_made_is_white_from_my_ability() {
    // My ability, their land, and what their pool holds after they tap it.
    for (ability, land, holds) in [
        (&FLARE, &LAKE, [1, 1, 0, 0, 0, 0]),
        (&GAUNTLET, &MOUNTAIN, [1, 0, 0, 1, 0, 0]),
    ] {
        let mut g = by_hand();
        let (me, them) = (g.me, g.them);
        g.give(me, ability.name, Zone::Battlefield);
        let land = g.give(them, land.name, Zone::Battlefield);
        resolve(&mut g, me, HALF_DAWN.name);
        let pass = index_of(&g.current(), Opt::Pass).expect("priority may be passed");
        g.choose(pass);
        activate(&mut g, land);
        assert_eq!(pool(&g, them), holds, "{}", ability.name);
    }
}

#[test]
fn a_type_their_land_made_is_white_or_stays_colorless() {
    let mut g = by_hand();
    let (me, them) = (g.me, g.them);
    g.give(me, FLARE.name, Zone::Battlefield);
    let land = g.give(them, MIXED.name, Zone::Battlefield);
    resolve(&mut g, me, HALF_DAWN.name);
    let pass = index_of(&g.current(), Opt::Pass).expect("priority may be passed");
    g.choose(pass);
    activate(&mut g, land);
    let d = g.current();
    let offered: Vec<ManaColor> = (d.candidates.options())
        .filter_map(|option| match option {
            Opt::Mana { color, .. } => Some(color),
            _ => None,
        })
        .collect();
    assert_eq!(offered, [ManaColor::White, ManaColor::Colorless], "{d:?}");
    let white = (d.candidates.options())
        .find(|option| matches!(option, Opt::Mana { color, .. } if *color == ManaColor::White));
    g.pick(white.expect("white"));
    assert_eq!(pool(&g, them), [1, 0, 0, 0, 1, 1]);
}

#[test]
fn their_payment_counts_the_white_mana_of_my_ability() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, FLARE.name, Zone::Battlefield);
    g.give(them, LAKE.name, Zone::Battlefield);
    let spell = g.give(them, FLASH.name, Zone::Hand);
    resolve(&mut g, me, HALF_DAWN.name);
    g.pick(Opt::Pass);
    g.decide();
    g.pick(cast(spell));
    while g.current().kind == crate::facade::DecisionKind::PaymentPlan {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(pool(&g, them), [0; 6]);
}

#[test]
fn a_land_could_produce_white_mana() {
    let mut g = by_hand();
    let me = g.me;
    g.give(me, LAKE.name, Zone::Battlefield);
    let source = g.give(me, POOL.name, Zone::Battlefield);
    resolve(&mut g, me, HALF_DAWN.name);
    activate(&mut g, source);
    assert_eq!(pool(&g, me), [1, 0, 0, 0, 0, 0]);
}

#[test]
fn it_ends_with_the_turn() {
    let mut g = by_hand();
    let me = g.me;
    let lake = g.give(me, LAKE.name, Zone::Battlefield);
    resolve(&mut g, me, DAWN.name);
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn {
        g.pick(Opt::Pass);
        g.decide();
    }
    while g.s.turn().priority() != me {
        g.pick(Opt::Pass);
        g.decide();
    }
    activate(&mut g, lake);
    assert_eq!(pool(&g, me), [0, 1, 0, 0, 0, 0]);
}

/// Whether `spell` can be cast from these permanents once `dawn` has resolved, and pays with all of them.
fn casts(dawn: &CardDef, permanents: &[&CardDef], hand: &[&CardDef], spell: &CardDef) -> bool {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for permanent in permanents {
        g.give(me, permanent.name, Zone::Battlefield);
    }
    for card in hand {
        g.give(me, card.name, Zone::Hand);
    }
    resolve(&mut g, me, dawn.name);
    let slot = g.give(me, spell.name, Zone::Hand);
    if !g.offers_cast(slot) {
        return false;
    }
    g.pick(cast(slot));
    while g.current().kind == crate::facade::DecisionKind::PaymentPlan {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.object(slot).zone(), Zone::Stack, "{}", spell.name);
    assert_eq!(pool(&g, me), [0; 6], "{}", spell.name);
    true
}

#[test]
fn a_payment_counts_the_white_mana_that_each_source_makes() {
    // The colors of the sources pay for white symbols, and for their own no more.
    assert!(casts(&HALF_DAWN, &[&LAKE, &LAKE], &[], &WHITE));
    assert!(casts(&HALF_DAWN, &[&SPARK], &[], &WHITE));
    assert!(casts(&HALF_DAWN, &[&LAKE], &[&GUIDE], &WHITE));
    assert!(casts(&HALF_DAWN, &[&LAKE, &BLOOM], &[], &WHITE));
    assert!(!casts(&HALF_DAWN, &[&LAKE], &[], &BLUE));
    assert!(!casts(&HALF_DAWN, &[&SPARK], &[], &RED_RED));
}

#[test]
fn white_mana_pays_for_symbols_of_every_color() {
    assert!(casts(&DAWN, &[&LAKE; 4], &[], &MANY));
    assert!(casts(&DAWN, &[&SPARK, &SPARK], &[], &MANY));
    assert!(!casts(&DAWN, &[&LAKE; 3], &[], &MANY));
    // Colorless is no color.
    assert!(!casts(&DAWN, &[&LAKE; 4], &[], &COLORLESS));
}
