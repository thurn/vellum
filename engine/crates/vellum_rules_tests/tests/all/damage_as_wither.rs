//! "All damage is dealt as though its source had wither" ([`PlayerRules::DAMAGE_AS_WITHER`]):
//! damage to a creature puts that many -1/-1 counters on it ([CR 120.3d]), whatever deals it and
//! from whatever zone, and damage to anything else is as it was.
//!
//! [CR 120.3d]: https://yawgatog.com/resources/magic-rules/#R1203d

use vellum_card::prelude::{
    Governed, Keywords, Objects, PlayerRules, Replacement, RuleChange, When, card,
};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

const fn creature(power: i8, toughness: i8, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

static ALL_DAMAGE: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Player(PlayerRules::DAMAGE_AS_WITHER),
    when: When::AsUsual,
};
/// "Damage can't be prevented. All damage is dealt as though its source had wither."
static TORMENT: CardDef = card(
    "Test Torment",
    &[enchantment(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        }),
        Ability::rule_change(&ALL_DAMAGE),
    ])],
);
/// The same sentence on a 1/1 creature, which can die in the combat it changes.
static TORMENTOR: CardDef = card(
    "Test Tormentor",
    &[creature(1, 1, &[Ability::rule_change(&ALL_DAMAGE)])],
);
/// "All damage is dealt to creatures your opponents control as though its source had wither."
static THEIRS: CardDef = card(
    "Test One-Sided Torment",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        ..ALL_DAMAGE
    })])],
);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3, &[])]);
static GIANT: CardDef = card("Test Giant", &[creature(4, 5, &[])]);
static WITHERER: CardDef = card(
    "Test Witherer",
    &[Face {
        keywords: Keywords::WITHER,
        ..creature(2, 2, &[])
    }],
);
static ASSASSIN: CardDef = card(
    "Test Assassin",
    &[Face {
        keywords: Keywords::DEATHTOUCH,
        ..creature(1, 1, &[])
    }],
);
/// "If this creature would be destroyed, regenerate it."
static REGROWER: CardDef = card(
    "Test Regrower",
    &[creature(
        2,
        2,
        &[Ability::replacing(&Replacement::regenerates_if_destroyed())],
    )],
);
/// "All damage that would be dealt to you is dealt to this creature instead."
static GUARD: CardDef = card(
    "Test Guard",
    &[creature(
        0,
        9,
        &[Ability::replacing(&Replacement::redirects_damage(
            Players::You,
            Objects::This,
        ))],
    )],
);
/// "If a source would deal damage to a permanent or player, it deals double that damage instead."
static FURNACE: CardDef = card(
    "Test Furnace",
    &[enchantment(&[Ability::replacing(
        &Replacement::multiplies_damage(2),
    )])],
);
static WALKER: CardDef = card(
    "Test Walker",
    &[Face::EMPTY.types(Types::PLANESWALKER).loyalty(5)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &TORMENT, &TORMENTOR, &THEIRS, &OGRE, &GIANT, &WITHERER, &ASSASSIN, &REGROWER, &GUARD,
    &FURNACE, &WALKER,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (1, TORMENT.name),
    (1, TORMENTOR.name),
    (1, THEIRS.name),
    (4, OGRE.name),
    (2, GIANT.name),
    (1, WITHERER.name),
    (1, ASSASSIN.name),
    (1, REGROWER.name),
    (1, GUARD.name),
    (1, FURNACE.name),
    (1, WALKER.name),
];

/// A game in which the starting player controls the permanents `mine`.
fn game(mine: &[&str]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in mine {
        g.give(g.me, name, Zone::Battlefield);
    }
    g
}

/// Deals `amount` damage outside combat, as an effect does, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) -> u8 {
    let source = g.s.object_ref(source);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

fn permanent(g: &Game, slot: Slot) -> Recipient {
    Recipient::Permanent(g.s.object_ref(slot))
}

/// The -1/-1 counters on the permanent in `slot` and the damage marked on it.
fn harm(g: &Game, slot: Slot) -> (u8, u8) {
    (
        g.s.counters_of(slot, CounterKind::MinusOne),
        g.s.object(slot).damage(),
    )
}

/// The starting player attacks with `attackers`, each blocked by the creature at the same place of
/// `blockers`. Returns once combat damage has been dealt and what follows from it is done.
fn combat(g: &mut Game, attackers: &[Slot], blockers: &[Slot]) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    let mut attacking = attackers.iter();
    let mut blocking = blockers.iter();
    let mut target = attackers.iter();
    loop {
        let d = g.decide();
        if g.s.turn().step() >= TurnStep::EndOfCombat {
            return;
        }
        match d.kind {
            DecisionKind::Attacker => match attacking.next() {
                Some(&slot) => g.pick(Opt::attack(slot)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker => match blocking.next() {
                Some(&slot) => g.pick(Opt::Block(slot)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(*target.next().expect("a blocker each")),
            _ => g.choose(Choice(0)),
        }
        if g.s.turn().step() == TurnStep::PostcombatMain {
            return;
        }
    }
}

/// The rule asks for the parts of the engine that wither needs only where a card has it.
#[test]
fn only_a_game_with_the_rule_pays_for_it() {
    const PLAIN: &Decklist = &[(40, LAND.name), (4, OGRE.name)];
    const RULE: &Decklist = &[(40, LAND.name), (4, TORMENT.name)];
    for (deck, needs) in [(PLAIN, false), (RULE, true)] {
        let g = Game::with(&CARDS, deck, Profile::EXACT);
        for capability in [
            Capability::DamageKeywords,
            Capability::CounterAnnihilation,
            Capability::GatherDamage,
            Capability::RecordsDamageSources,
        ] {
            assert_eq!(g.t.can(capability), needs);
        }
        assert!(!g.t.can(Capability::PlayerCounters));
    }
}

/// A permanent deals damage, a card in a graveyard, and one in a hand, as a cycled card does.
#[test]
fn a_creature_gets_counters_from_a_source_in_any_zone() {
    for zone in [Zone::Battlefield, Zone::Graveyard, Zone::Hand] {
        let mut g = game(&[TORMENT.name]);
        let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
        let source = g.give(g.me, OGRE.name, zone);
        let to = permanent(&g, giant);
        assert_eq!(deal(&mut g, source, to, 3), 3);
        assert_eq!(harm(&g, giant), (3, 0), "{zone:?}");
        g.decide();
        assert_eq!(g.s.derived(giant).toughness, 2);
    }
}

#[test]
fn a_player_and_a_planeswalker_are_dealt_damage_as_before() {
    let mut g = game(&[TORMENT.name]);
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let walker = g.give(g.them, WALKER.name, Zone::Battlefield);
    let player = Recipient::Player(g.them);
    assert_eq!(deal(&mut g, ogre, player, 3), 3);
    assert_eq!(g.s.player(g.them).life(), 17);
    assert_eq!(g.s.player_counters_of(g.them, CounterKind::Poison), 0);
    let to = permanent(&g, walker);
    assert_eq!(deal(&mut g, ogre, to, 3), 3);
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 2);
    assert_eq!(harm(&g, walker), (0, 0));
}

/// A source with wither already deals its damage as counters, which it does once.
#[test]
fn a_source_with_wither_puts_its_counters_once() {
    let mut g = game(&[TORMENT.name]);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    let source = g.give(g.me, WITHERER.name, Zone::Battlefield);
    let to = permanent(&g, giant);
    deal(&mut g, source, to, 2);
    assert_eq!(harm(&g, giant), (2, 0));
}

/// The rule reads who controls the creature that is dealt the damage, not who controls the source.
#[test]
fn a_rule_about_some_players_is_for_their_creatures() {
    let mut g = game(&[THEIRS.name]);
    let mine = g.give(g.me, GIANT.name, Zone::Battlefield);
    let theirs = g.give(g.them, GIANT.name, Zone::Battlefield);
    for (source, hurt, counters, marked) in [(mine, theirs, 3, 0), (theirs, mine, 0, 3)] {
        let to = permanent(&g, hurt);
        deal(&mut g, source, to, 3);
        assert_eq!(harm(&g, hurt), (counters, marked));
    }
}

/// Counters leave the creature with toughness 0, which is no destruction (see CR 704.5f), so
/// regeneration does not save it. One deathtouch damage still destroys it (see CR 702.2b), which
/// regeneration replaces.
#[test]
fn lethal_counters_are_no_destruction_and_deathtouch_is() {
    let mut g = game(&[TORMENT.name]);
    let regrower = g.give(g.them, REGROWER.name, Zone::Battlefield);
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let to = permanent(&g, regrower);
    deal(&mut g, ogre, to, 2);
    g.decide();
    assert_eq!(g.s.object(regrower).zone(), Zone::Graveyard);

    let mut g = game(&[TORMENT.name]);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    let regrower = g.give(g.them, REGROWER.name, Zone::Battlefield);
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
    for hurt in [giant, regrower] {
        let to = permanent(&g, hurt);
        deal(&mut g, assassin, to, 1);
        assert_eq!(harm(&g, hurt), (1, 0));
    }
    g.decide();
    assert_eq!(g.s.object(giant).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(regrower).zone(), Zone::Battlefield);
    assert!(g.s.object(regrower).is_tapped());
}

/// Doubled damage puts twice as many counters, and damage dealt to a creature in place of its
/// controller puts them on that creature.
#[test]
fn other_replacements_of_the_damage_still_apply() {
    let mut g = game(&[TORMENT.name, FURNACE.name]);
    let guard = g.give(g.them, GUARD.name, Zone::Battlefield);
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let to = permanent(&g, guard);
    assert_eq!(deal(&mut g, ogre, to, 1), 2);
    assert_eq!(harm(&g, guard), (2, 0));

    let mut g = game(&[TORMENT.name]);
    let guard = g.give(g.them, GUARD.name, Zone::Battlefield);
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let player = Recipient::Player(g.them);
    assert_eq!(deal(&mut g, ogre, player, 3), 3);
    assert_eq!(g.s.player(g.them).life(), 20);
    assert_eq!(harm(&g, guard), (3, 0));
}

/// The permanent with the ability dies in the same combat. All of that combat's damage was dealt
/// at one time (see CR 510.2) while it was there, so the other pair of creatures keeps counters and no marked damage.
#[test]
fn damage_dealt_as_the_source_of_the_rule_dies_is_counters_too() {
    let mut g = game(&[]);
    let tormentor = g.give(g.me, TORMENTOR.name, Zone::Battlefield);
    let giant = g.give(g.me, GIANT.name, Zone::Battlefield);
    let blockers = [(); 2].map(|()| g.give(g.them, OGRE.name, Zone::Battlefield));
    combat(&mut g, &[tormentor, giant], &blockers);
    assert_eq!(g.s.object(tormentor).zone(), Zone::Graveyard);
    assert_eq!(harm(&g, giant), (3, 0));
    assert_eq!(harm(&g, blockers[0]), (1, 0));
    assert_eq!(g.s.object(blockers[1]).zone(), Zone::Graveyard);
}
