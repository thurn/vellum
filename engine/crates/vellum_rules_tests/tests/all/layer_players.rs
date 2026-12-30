//! Static abilities whose layer reads who the monarch is or whom their creature attacks, a copy
//! that keeps its own color, and an Aura that lets no other Aura enchant what it enchants, with
//! test-only cards.

use vellum_card::effect::build::{become_copy_except, creature, nth_target};
use vellum_card::phrases::pt_are;
use vellum_card::prelude::{card, permanents};
use vellum_card::{
    Ability, Amount, CardDef, Colors, Condition, CopyChange, CopyException, Cost, ExceptIx, Face,
    Filter, Governed, Keywords, LayerSpec, ManaCost, Modification, ObjectAbility, Objects,
    PermanentRule, PlayerDesignation, Players, RuleChange, Subtype, SubtypeWords, Subtypes,
    TargetSpec, Types, When,
};

use super::LAND;
use super::cast::Game;
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        colors: Colors::GREEN,
        ..FREE.types(Types::CREATURE).power_toughness(2, 2)
    }],
);

/// "As long as you're the monarch, permanents you control have hexproof."
static REGENT: CardDef = card(
    "Test Regent",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(8, 8)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Whose(&Players::You)),
            condition: Some(Condition::Holds(Players::You, PlayerDesignation::Monarch)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        })])],
);

/// The creatures of the defending player while it is attacking, and its controller's while it isn't.
static CREATURES: Amount = Amount::If {
    condition: &Condition::Is(Objects::This, Filter::Attacking),
    then: &Amount::Count(&permanents(Filter::All(&[
        creature(),
        Filter::Whose(&Players::DefendingPlayer),
    ]))),
    otherwise: &Amount::Count(&permanents(Filter::All(&[
        creature(),
        Filter::Whose(&Players::You),
    ]))),
};
static LIEGE: CardDef = card(
    "Test Liege",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(0, 0)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CREATURES, &CREATURES)],
        })])],
);
static WALKER: CardDef = card(
    "Test Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        ..FREE
    }],
);

/// "{0}: Target creature becomes a copy of target creature, except it doesn't copy that creature's
/// color."
static MIRROR: CardDef = card(
    "Test Mirror",
    &[Face {
        colors: Colors::BLUE,
        ..FREE.types(Types::CREATURE).power_toughness(1, 1)
    }
    .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE))
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(&become_copy_except(
            nth_target(0),
            nth_target(1),
            ExceptIx::new(0),
        ))])
    .excepts(&[CopyException(&[CopyChange::KeepColors])])],
);
/// A colorless creature by devoid, though its mana cost is red.
static DEVOID: CardDef = card(
    "Test Devoid",
    &[Face {
        colors: Colors::RED,
        keywords: Keywords::DEVOID,
        ..FREE.types(Types::CREATURE).power_toughness(3, 3)
    }],
);

const AURA: Face = Face {
    subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
    ..FREE.types(Types::ENCHANTMENT)
};
static PLAIN_AURA: CardDef = card(
    "Test Aura",
    &[AURA.abilities(&[Ability::spell().target(&TargetSpec::creature())])],
);
/// "Enchanted creature can't be enchanted by other Auras."
static LONELY: CardDef = card(
    "Test Lonely Aura",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::AttachedTo,
                rule: PermanentRule::CantBeEnchantedByOthers,
            },
            when: When::AsUsual,
        }),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &REGENT,
    &LIEGE,
    &WALKER,
    &MIRROR,
    &DEVOID,
    &PLAIN_AURA,
    &LONELY,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (6, BEAR.name),
    (2, REGENT.name),
    (2, LIEGE.name),
    (2, WALKER.name),
    (2, MIRROR.name),
    (2, DEVOID.name),
    (2, PLAIN_AURA.name),
    (2, LONELY.name),
];
const PLAIN_DECK: &Decklist = &[(30, LAND.name), (10, BEAR.name)];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
}

/// The monarch changes no permanent, so the table says whether its change marks the results stale
/// (see CR 726.3): "As a player becomes the monarch, the current monarch ceases to be the monarch."
#[test]
fn a_new_monarch_marks_the_layers_stale_only_where_a_card_asks() {
    let mut plain = Game::with(&CARDS, PLAIN_DECK, Profile::EXACT);
    assert!(!plain.t.can(Capability::LayersReadMonarch));
    refresh(&mut plain);
    plain.s.crown_moved(&plain.t);
    assert!(!plain.s.is_derived_stale());

    let mut g = game();
    let regent = g.give(g.me, REGENT.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let hexproof = |g: &Game, slot| g.s.derived(slot).keywords.contains(Keywords::HEXPROOF);
    refresh(&mut g);
    assert!(!hexproof(&g, regent), "nobody is the monarch");
    for (player, holds) in [(g.me, true), (g.them, false), (g.me, true)] {
        let _ = g.s.take_designation(player, PlayerDesignation::Monarch);
        g.s.crown_moved(&g.t);
        assert!(g.s.is_derived_stale());
        refresh(&mut g);
        assert_eq!(hexproof(&g, regent), holds);
        assert!(!hexproof(&g, bear), "another player's creature");
    }
}

/// Declares `attacker` attacking the player or `walker`, and stops before blockers are declared.
fn attack(g: &mut Game, attacker: Slot, walker: Option<Slot>) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Blocker => break,
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker if g.s.object(attacker).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(attacker)),
            DecisionKind::AttackTarget => g.pick(Opt::Defender(walker)),
            other => panic!("unexpected {other:?}"),
        }
    }
}

/// See CR 508.5: "the defending player it's referring to is the player that creature is attacking,
/// the controller of the planeswalker that creature is attacking".
#[test]
fn a_size_counts_the_defending_players_permanents_while_it_attacks() {
    for at_walker in [false, true] {
        let mut g = game();
        let liege = g.give(g.me, LIEGE.name, Zone::Battlefield);
        g.give(g.me, BEAR.name, Zone::Battlefield);
        g.give(g.me, BEAR.name, Zone::Battlefield);
        let walker = g.give(g.them, WALKER.name, Zone::Battlefield);
        let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
        refresh(&mut g);
        let size = |g: &Game| (g.s.power(&g.t, liege), g.s.toughness(&g.t, liege));
        assert_eq!(size(&g), (3, 3), "itself and two others");
        attack(&mut g, liege, at_walker.then_some(walker));
        assert_eq!(size(&g), (1, 1));
        // The count goes on as the defending player's creatures come and go.
        let another = g.give(g.them, BEAR.name, Zone::Battlefield);
        refresh(&mut g);
        assert_eq!(size(&g), (2, 2));
        for gone in [bear, another] {
            g.s.move_object(&mut Sink::off(), gone, Zone::Graveyard, Place::Top)
                .unwrap();
        }
        refresh(&mut g);
        assert_eq!(size(&g), (0, 0));
    }
}

/// See CR 604.3: a card that is no permanent isn't attacking, so it counts what its owner controls.
#[test]
fn a_size_off_the_battlefield_counts_its_owners_permanents() {
    let mut g = game();
    let liege = g.give(g.me, LIEGE.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.them, BEAR.name, Zone::Battlefield);
    g.give(g.them, BEAR.name, Zone::Battlefield);
    refresh(&mut g);
    assert_eq!((g.s.power(&g.t, liege), g.s.toughness(&g.t, liege)), (1, 1));
}

/// `copier` becomes a copy of `of` by the ability of `mirror`.
fn copies(g: &mut Game, mirror: Slot, copier: Slot, of: Slot) {
    g.pick(Opt::Activate {
        slot: mirror,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(copier);
    g.pick_object(of);
    g.pass_both();
    refresh(g);
}

/// See CR 707.9c: "the affected objects instead retain their original values", which are those of
/// the permanent that becomes the copy, not of the card with the ability. A copy of the copy has
/// them too (see CR 707.9b), and an ability of the original that defines its color isn't copied (see
/// CR 707.9d).
#[test]
fn a_copy_that_keeps_its_color_is_copied_with_it() {
    let mut g = game();
    let mirror = g.give(g.me, MIRROR.name, Zone::Battlefield);
    let other = g.give(g.me, MIRROR.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let devoid = g.give(g.them, DEVOID.name, Zone::Battlefield);
    refresh(&mut g);
    let colors = |g: &Game, slot| g.s.derived(slot).colors;
    assert_eq!(colors(&g, devoid), Colors::NONE);

    copies(&mut g, mirror, bear, devoid);
    assert_eq!(g.s.derived(bear).power, 3);
    assert_eq!(colors(&g, bear), Colors::GREEN);
    assert!(!g.s.derived(bear).keywords.contains(Keywords::DEVOID));

    // The devoid creature stays colorless as it copies the green one.
    copies(&mut g, mirror, devoid, other);
    assert_eq!(g.s.derived(devoid).power, 1);
    assert_eq!(colors(&g, devoid), Colors::NONE);

    // The copy of the copy, without the exception, takes the first copier's color.
    let copied = g.s.copiable(bear);
    let last = g.s.permanent_at(other).unwrap();
    let from = g.s.card_really_is(other);
    g.s.become_copy(
        &g.t,
        from,
        last,
        copied,
        crate::facade::state::Duration::Indefinite,
    )
    .unwrap();
    refresh(&mut g);
    assert_eq!(colors(&g, other), Colors::GREEN);
}

/// Casts a card of this name from the hand onto `host`, stops once it has resolved, and says which
/// card it was: one option stands for every identical card in the hand.
fn enchant(g: &mut Game, name: &str, host: Slot) -> Slot {
    let d = g.decide();
    let (cast, aura) = (0..d.len())
        .filter_map(|i| d.candidates.option(crate::facade::Choice::at(i)))
        .find_map(|opt| match opt {
            Opt::Cast { slot, .. } if g.s.definition_name(&g.t, slot) == name => Some((opt, slot)),
            _ => None,
        })
        .expect("the Aura may be cast");
    g.pick(cast);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(host);
    }
    g.pass_both();
    g.decide();
    aura
}

/// See CR 704.5m: "If an Aura is attached to an illegal object or player ... that Aura is put into
/// its owner's graveyard." Only the enchant ability says what an Aura spell can target (see CR
/// 303.4a), so another Aura is cast on the creature and doesn't stay.
#[test]
fn no_other_aura_stays_on_what_it_enchants() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let elsewhere = g.give(g.them, BEAR.name, Zone::Battlefield);
    let zone = |g: &Game, slot| g.s.object(slot).zone();
    g.at(g.me, TurnStep::PrecombatMain);
    // All in hand from the start, so that there is a spell to cast after each one resolves.
    for name in [PLAIN_AURA.name, PLAIN_AURA.name, LONELY.name, LONELY.name] {
        g.give(g.me, name, Zone::Hand);
    }

    let before = enchant(&mut g, PLAIN_AURA.name, bear);
    let away = enchant(&mut g, PLAIN_AURA.name, elsewhere);
    let lonely = enchant(&mut g, LONELY.name, bear);
    assert_eq!(zone(&g, before), Zone::Graveyard, "it was there first");
    assert_eq!(zone(&g, away), Zone::Battlefield, "on another creature");
    assert_eq!(g.s.object(lonely).attached_to(), Some(bear));

    // A second one and the first each say it of the other, and both go at once (see CR 704.3). It is
    // no scenario of the card, because neither oracle plays it: XMage puts them into the graveyard
    // one at a time, so the second stays, and Forge won't let the second target the creature.
    let second = enchant(&mut g, LONELY.name, bear);
    assert_eq!(zone(&g, lonely), Zone::Graveyard);
    assert_eq!(zone(&g, second), Zone::Graveyard);
}
