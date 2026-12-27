//! Bans on casting spells with an even or an odd mana value: the values of X each leaves, alone and
//! beside an upper limit, a cost that falls with the mana value and targets that X decides.

use vellum_card::effect::build::{destroy, target};
use vellum_card::prelude::{mana_value_at_least, mana_value_even, mana_value_odd};
use vellum_card::{
    Ability, Amount, CardDef, Comparison, Face, Filter, Governed, ManaColor, ManaCost, Players,
    RuleChange, SpellCost, Stat, StatValue, TargetKind, TargetSpec, Types, When, card, mana,
};

use super::cast::{Game, ISLAND, cast};
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Step, apply,
    next,
};

/// An artifact that says no player casts the spells `spells` accepts.
const fn ban(rule: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(rule)
}

const fn never(spells: Filter) -> RuleChange {
    RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(spells),
        when: When::Never,
    }
}

static NO_EVEN: CardDef = card(
    "Test Even Ban",
    &[ban(&[Ability::rule_change(&never(mana_value_even()))])],
);
static NO_ODD: CardDef = card(
    "Test Odd Ban",
    &[ban(&[Ability::rule_change(&never(mana_value_odd()))])],
);
static NO_EVEN_ARTIFACTS: CardDef = card(
    "Test Even Artifact Ban",
    &[ban(&[Ability::rule_change(&never(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        mana_value_even(),
    ])))])],
);
static AT_MOST_THREE: CardDef = card(
    "Test Three Limit",
    &[ban(&[Ability::rule_change(&never(Filter::stat(
        Stat::ManaValue,
        Comparison::MoreThan,
        StatValue::Amount(&Amount::Fixed(3)),
    )))])],
);
/// "Spells you cast with mana value 4 or greater cost {2} less to cast."
static DISCOUNT: CardDef = card(
    "Test Discount",
    &[ban(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        mana_value_at_least(4),
        SpellCost::Less(2),
    ))])],
);

static ONE_X: CardDef = card(
    "Test One X",
    &[Face::EMPTY.types(Types::ARTIFACT).cost(ManaCost::X)],
);
static ONE_MORE: CardDef = card(
    "Test One And X",
    &[Face::EMPTY.types(Types::SORCERY).cost(mana("{X}{1}"))],
);
static TWO_X: CardDef = card(
    "Test Two X",
    &[Face::EMPTY.types(Types::ARTIFACT).cost(mana("{X}{X}"))],
);
static THREE_X: CardDef = card(
    "Test Three X",
    &[Face::EMPTY.types(Types::ARTIFACT).cost(mana("{X}{X}{X}"))],
);
/// {X}: Destroy target creature with power X or less.
static AIMED: CardDef = card(
    "Test Aimed X",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .cost(ManaCost::X)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
                ]),
            ))
            .effect(&destroy(target()))])],
);
static BEAR: CardDef = card(
    "Test Parity Bear",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(ManaCost::generic(2))
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND,
    &NO_EVEN,
    &NO_ODD,
    &NO_EVEN_ARTIFACTS,
    &AT_MOST_THREE,
    &DISCOUNT,
    &ONE_X,
    &ONE_MORE,
    &TWO_X,
    &THREE_X,
    &AIMED,
    &BEAR,
]);

const DECK: &Decklist = &[
    (20, ISLAND.name),
    (1, NO_EVEN.name),
    (1, NO_ODD.name),
    (1, NO_EVEN_ARTIFACTS.name),
    (1, AT_MOST_THREE.name),
    (1, DISCOUNT.name),
    (1, ONE_X.name),
    (1, ONE_MORE.name),
    (1, TWO_X.name),
    (1, THREE_X.name),
    (1, AIMED.name),
    (1, BEAR.name),
];

/// The values of X that a player with `mana` may announce for `spell` with `beside` on the
/// battlefield, or none where the spell can't be cast.
fn values(spell: &CardDef, mana: u8, beside: &[&CardDef]) -> Vec<u8> {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for permanent in beside {
        g.give(g.me, permanent.name, Zone::Battlefield);
    }
    g.s.add_mana(g.me, None, ManaColor::Colorless, mana)
        .unwrap();
    let slot = g.give(g.me, spell.name, Zone::Hand);
    if !g.offers_cast(slot) {
        return Vec::new();
    }
    g.pick(cast(slot));
    let d = g.current();
    if d.kind != DecisionKind::X {
        // A sole value is announced without a question.
        return vec![g.s.stack().last().unwrap().x];
    }
    d.candidates
        .options()
        .map(|option| match option {
            Opt::Number(n) => n,
            option => panic!("expected an X value, got {option:?}"),
        })
        .collect()
}

/// "X is treated as the number chosen for it while the object is on the stack." (see CR 202.3e), so
/// one {X} leaves every second value, and {X}{X} is even whatever is chosen.
#[test]
fn a_ban_on_one_parity_leaves_every_second_x() {
    assert_eq!(values(&ONE_X, 6, &[&NO_EVEN]), [1, 3, 5]);
    assert_eq!(values(&ONE_X, 6, &[&NO_ODD]), [0, 2, 4, 6]);
    assert_eq!(values(&ONE_MORE, 6, &[&NO_EVEN]), [0, 2, 4]);
    assert_eq!(values(&ONE_MORE, 6, &[&NO_ODD]), [1, 3, 5]);
    assert_eq!(values(&THREE_X, 9, &[&NO_EVEN]), [1, 3]);
    assert_eq!(values(&TWO_X, 5, &[&NO_ODD]), [0, 1, 2]);
    assert!(values(&TWO_X, 5, &[&NO_EVEN]).is_empty());
}

/// With no mana the only X is 0, which is even, and one mana leaves 1 alone.
#[test]
fn the_least_x_is_the_first_that_the_ban_leaves() {
    assert!(values(&ONE_X, 0, &[&NO_EVEN]).is_empty());
    assert_eq!(values(&ONE_X, 1, &[&NO_EVEN]), [1]);
    assert!(values(&ONE_MORE, 1, &[&NO_ODD]).is_empty());
    assert_eq!(values(&ONE_MORE, 2, &[&NO_ODD]), [1]);
}

#[test]
fn both_bans_together_stop_every_spell() {
    assert!(values(&ONE_X, 6, &[&NO_EVEN, &NO_ODD]).is_empty());
    assert!(values(&BEAR, 6, &[&NO_ODD, &NO_EVEN]).is_empty());
}

/// The ban names artifact spells, so a sorcery's X is any that can be paid.
#[test]
fn a_ban_on_one_kind_of_spell_leaves_the_others_every_x() {
    assert_eq!(values(&ONE_X, 4, &[&NO_EVEN_ARTIFACTS]), [1, 3]);
    assert_eq!(values(&ONE_MORE, 4, &[&NO_EVEN_ARTIFACTS]), [0, 1, 2, 3]);
}

#[test]
fn an_upper_limit_still_ends_the_values() {
    assert_eq!(values(&ONE_X, 9, &[&NO_EVEN, &AT_MOST_THREE]), [1, 3]);
    assert_eq!(values(&ONE_X, 9, &[&NO_ODD, &AT_MOST_THREE]), [0, 2]);
}

/// X = 5 costs {3} after the discount, though X = 4 between them can't be chosen.
#[test]
fn a_cost_that_falls_is_found_past_a_banned_x() {
    assert_eq!(values(&ONE_X, 3, &[&NO_EVEN, &DISCOUNT]), [1, 3, 5]);
    assert_eq!(values(&ONE_X, 2, &[&NO_ODD, &DISCOUNT]), [0, 2, 4]);
    // {X}{1} at X = 3 has mana value 4 and costs {2}, and X = 1 costs {2} too.
    assert_eq!(values(&ONE_MORE, 2, &[&NO_ODD, &DISCOUNT]), [1, 3]);
}

/// X must be 2 or more for the 2/2 to be a target.
#[test]
fn targets_that_x_decides_leave_every_second_x_from_the_first() {
    assert_eq!(values(&AIMED, 8, &[&NO_EVEN, &BEAR]), [3, 5, 7]);
    assert_eq!(values(&AIMED, 8, &[&NO_ODD, &BEAR]), [2, 4, 6, 8]);
    assert!(values(&AIMED, 2, &[&NO_EVEN, &BEAR]).is_empty());
    assert_eq!(values(&AIMED, 9, &[&NO_EVEN, &AT_MOST_THREE, &BEAR]), [3]);
}

/// A game that offers a few of very many values offers only ones the ban leaves, the greatest among
/// them, with and without targets that X decides.
#[test]
fn a_million_mana_still_offers_the_greatest_x_the_ban_leaves() {
    for spell in [&ONE_X, &AIMED] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.give(g.me, NO_EVEN.name, Zone::Battlefield);
        g.give(g.me, BEAR.name, Zone::Battlefield);
        g.give(g.me, spell.name, Zone::Hand);
        let mut large = g.s.widen();
        large
            .add_mana(g.me, None, ManaColor::Colorless, 1_000_000)
            .unwrap();
        let mut scratch = Scratch::<Large>::new();
        let Step::Decide(d) = next(&mut large, &g.t, &mut scratch, &mut Replay) else {
            panic!("expected priority");
        };
        let choice = (d.candidates.options())
            .position(|option| matches!(option, Opt::Cast { .. }))
            .expect("can cast the spell");
        let choice = Choice(u16::try_from(choice).unwrap());
        apply(&mut large, &g.t, &mut scratch, &mut Replay, choice);
        let Step::Decide(d) = next(&mut large, &g.t, &mut scratch, &mut Replay) else {
            panic!("expected the values of X");
        };
        assert_eq!(d.kind, DecisionKind::X);
        let offered: Vec<u64> = (d.candidates.options())
            .map(|option| match option {
                Opt::Number(n) => n,
                option => panic!("expected an X value, got {option:?}"),
            })
            .collect();
        assert!(offered.iter().all(|x| x % 2 == 1), "{offered:?}");
        assert_eq!(offered.last(), Some(&999_999), "{}", spell.name);
    }
}
