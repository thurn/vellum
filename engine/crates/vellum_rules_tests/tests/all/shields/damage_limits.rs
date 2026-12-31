//! Static abilities that prevent, lower or redirect damage by how much of it a source would deal
//! ([`Rewrite::PreventAllIfAtMost`], [`Rewrite::AtMost`]), by the colors of the two creatures
//! ([`Rewrite::PreventAllIfSharesColor`]) or to the controller of the source
//! ([`Rewrite::DealtToSourceController`], CR 614.9), with test-only cards.
//!
//! [`Rewrite::PreventAllIfAtMost`]: vellum_card::Rewrite::PreventAllIfAtMost
//! [`Rewrite::AtMost`]: vellum_card::Rewrite::AtMost
//! [`Rewrite::PreventAllIfSharesColor`]: vellum_card::Rewrite::PreventAllIfSharesColor
//! [`Rewrite::DealtToSourceController`]: vellum_card::Rewrite::DealtToSourceController

use vellum_card::effect::build::{
    creature, damage_from, deal_damage_to_any_target, deal_unpreventable_damage_to_any_target,
    permanents, prevent_next_damage_to_any_target, sacrifice, sequence, this,
};
use vellum_card::phrases::instant_or_sorcery;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, ChosenKind, Colors, Cost, DamageMatch, Face, Filter, Keywords,
    ManaCost, Players, Recipients, Replacement, SpecIx, TargetSpec, Types, Zone as CardZone,
};

use vellum_kernel::chosen::ChosenValue;

use super::super::LAND;
use super::super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{CounterKind, ObjectRef, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const ENCHANTMENT: Face = FREE.types(Types::ENCHANTMENT);
const RED_CREATURE: Face = Face {
    colors: Colors::RED,
    ..FREE.types(Types::CREATURE).power_toughness(2, 9)
};
const RED_INSTANT: Face = Face {
    colors: Colors::RED,
    ..FREE.types(Types::INSTANT)
};

/// "If a source would deal 3 or less damage to this creature, prevent that damage."
static GIANT: CardDef = card(
    "Test Giant",
    &[
        RED_CREATURE.abilities(&[Ability::replacing(&Replacement::prevents_damage_up_to(
            &DamageMatch {
                to: Some(Recipients::Permanents(this())),
                ..DamageMatch::ANY
            },
            3,
        ))]),
    ],
);
/// "If a source would deal 4 or more damage to a permanent or player, that source deals 3 damage to
/// that permanent or player instead."
static PRESENCE: CardDef = card(
    "Test Presence",
    &[
        ENCHANTMENT.abilities(&[Ability::replacing(&Replacement::limits_damage_to(
            &DamageMatch::ANY,
            3,
        ))]),
    ],
);
/// "As this enchantment enters, choose a color. If an instant or sorcery spell of the chosen color
/// would deal damage to you, it deals that damage to its controller instead."
static JUDGMENT: CardDef = card(
    "Test Judgment",
    &[ENCHANTMENT.abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::replacing(&Replacement::redirects_damage_to_source_controller(
            &DamageMatch {
                source: Filter::All(&[
                    instant_or_sorcery(),
                    Filter::InZone(CardZone::Stack),
                    Filter::Chosen(ChosenKind::Color),
                ]),
                to: Some(Recipients::Players(Players::You)),
                combat: None,
            },
        )),
    ])],
);
/// "Prevent all damage that would be dealt to a creature by another creature if they share a color."
static PLANS: CardDef = card(
    "Test Plans",
    &[ENCHANTMENT.abilities(&[Ability::replacing(
        &Replacement::prevents_damage_sharing_color(&DamageMatch {
            source: creature(),
            to: Some(Recipients::Permanents(permanents(creature()))),
            combat: None,
        }),
    )])],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[ENCHANTMENT.abilities(&[Ability::replacing(&Replacement::multiplies_damage(2))])],
);
static RED: CardDef = card("Test Red", &[RED_CREATURE]);
/// "{0}: Sacrifice this creature. It deals 2 damage to any target."
static MARTYR: CardDef = card(
    "Test Martyr",
    &[RED_CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            sacrifice(this()),
            deal_damage_to_any_target(2),
        ]))])],
);
static GOLD: CardDef = card(
    "Test Gold",
    &[Face {
        colors: Colors::RED.union(Colors::BLUE),
        ..RED_CREATURE
    }],
);
static BLUE: CardDef = card(
    "Test Blue",
    &[Face {
        colors: Colors::BLUE,
        ..RED_CREATURE
    }],
);
static GOLEM: CardDef = card(
    "Test Golem",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static WALKER: CardDef = card(
    "Test Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(7),
        ..FREE
    }],
);
/// "Lifelink. Test Bolt deals 4 damage to any target."
static BOLT: CardDef = card(
    "Test Bolt",
    &[RED_INSTANT
        .keywords(Keywords::LIFELINK)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4))])],
);
static BLUE_BOLT: CardDef = card(
    "Test Blue Bolt",
    &[Face {
        colors: Colors::BLUE,
        ..RED_INSTANT
    }
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])],
);
/// "Test Spite deals 4 damage to any target. The damage can't be prevented."
static SPITE: CardDef = card(
    "Test Spite",
    &[RED_INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_unpreventable_damage_to_any_target(4))])],
);
static SMALL_SPITE: CardDef = card(
    "Test Small Spite",
    &[RED_INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_unpreventable_damage_to_any_target(3))])],
);
/// "Prevent the next 1 damage that would be dealt to any target this turn."
static MENDING: CardDef = card(
    "Test Mending",
    &[RED_INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage_to_any_target(1))])],
);
/// "Each creature deals 2 damage to any target."
static GANG: CardDef = card(
    "Test Gang",
    &[
        RED_INSTANT.abilities(&[Ability::spell().target(&TargetSpec::any_target()).effect(
            &damage_from(
                permanents(creature()),
                &Recipients::target(SpecIx::new(0)),
                Amount::Fixed(2),
            ),
        )]),
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIANT,
    &PRESENCE,
    &JUDGMENT,
    &PLANS,
    &DOUBLER,
    &RED,
    &MARTYR,
    &GOLD,
    &BLUE,
    &GOLEM,
    &WALKER,
    &BOLT,
    &BLUE_BOLT,
    &SPITE,
    &SMALL_SPITE,
    &MENDING,
    &GANG,
]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (2, GIANT.name),
    (2, PRESENCE.name),
    (2, JUDGMENT.name),
    (2, PLANS.name),
    (2, DOUBLER.name),
    (4, RED.name),
    (2, MARTYR.name),
    (2, GOLD.name),
    (2, BLUE.name),
    (4, GOLEM.name),
    (2, WALKER.name),
    (2, BOLT.name),
    (2, BLUE_BOLT.name),
    (2, SPITE.name),
    (2, SMALL_SPITE.name),
    (2, MENDING.name),
    (2, GANG.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn arrives(g: &mut Game, player: Seat, card: &CardDef) -> Slot {
    g.give(player, card.name, Zone::Battlefield)
}

/// `player`'s Judgment enters with red chosen.
fn judges(g: &mut Game, player: Seat) {
    let judgment = arrives(g, player, &JUDGMENT);
    (g.s.link_chosen(judgment, ChosenValue::Color(Colors::RED))).unwrap();
}

/// The player whose turn it is casts `card` at `at`, and it resolves up to a question about the damage.
fn casts(g: &mut Game, card: &CardDef, at: Opt) {
    let spell = g.give(g.me, card.name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::Target {
        answers(g, at);
    }
    g.pass_both();
}

/// Answers with `opt`, whether the question lists options or objects alone.
fn answers(g: &mut Game, opt: Opt) {
    let d = g.current();
    let object = if let Opt::Object(slot) = opt {
        object_index(&d, slot)
    } else {
        None
    };
    let choice = index_of(&d, opt).or(object).expect("an answer on offer");
    g.choose(choice);
}

/// `from` deals `amount` damage to `to`, outside any spell.
fn deals(g: &mut Game, from: ObjectRef, to: Slot, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let to = Recipient::Permanent(g.s.object_ref(to));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, from, to, amount, false).unwrap();
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

/// 3 damage is prevented and 4 is dealt, and damage that can't be prevented is dealt too.
#[test]
fn a_little_damage_is_prevented_and_more_is_dealt() {
    for (amount, dealt) in [(1, 0), (3, 0), (4, 4)] {
        let mut g = game();
        let me = g.me;
        let giant = arrives(&mut g, me, &GIANT);
        let source = arrives(&mut g, me, &GOLEM);
        let source = g.s.object_ref(source);
        deals(&mut g, source, giant, amount);
        assert_eq!(i64::from(g.s.object(giant).damage()), dealt);
    }
    let mut g = game();
    let me = g.me;
    let giant = arrives(&mut g, me, &GIANT);
    casts(&mut g, &SMALL_SPITE, Opt::Object(giant));
    assert_eq!(g.s.object(giant).damage(), 3);
}

/// Three sources deal 2 damage each at one time, and each is judged alone.
#[test]
fn each_source_is_judged_by_what_it_deals_alone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let giant = arrives(&mut g, me, &GIANT);
    for player in [me, them] {
        arrives(&mut g, player, &GOLEM);
    }
    casts(&mut g, &GANG, Opt::Object(giant));
    assert_eq!(g.s.object(giant).damage(), 0);
}

/// See CR 616.1: 4 damage is too much, until a shield prevents 1 of it.
#[test]
fn damage_is_judged_by_what_is_left_of_it() {
    let mut g = game();
    let me = g.me;
    let giant = arrives(&mut g, me, &GIANT);
    casts(&mut g, &MENDING, Opt::Object(giant));
    casts(&mut g, &BOLT, Opt::Object(giant));
    assert_eq!(g.s.object(giant).damage(), 0);
}

/// Damage to a player, a creature and a planeswalker is lowered to 3, and so is damage that can't be
/// prevented. 3 damage stays as it is.
#[test]
fn a_source_deals_no_more_than_the_limit() {
    for spell in [&BOLT, &SPITE, &SMALL_SPITE] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        arrives(&mut g, me, &PRESENCE);
        let before = life(&g, them);
        casts(&mut g, spell, Opt::Player(them));
        assert_eq!(life(&g, them), before - 3, "{}", spell.name);
    }
    let mut g = game();
    let (me, them) = (g.me, g.them);
    arrives(&mut g, me, &PRESENCE);
    let red = arrives(&mut g, me, &RED);
    let walker = arrives(&mut g, them, &WALKER);
    casts(&mut g, &BOLT, Opt::Object(red));
    casts(&mut g, &SPITE, Opt::Object(walker));
    assert_eq!(g.s.object(red).damage(), 3);
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 4);
}

/// See CR 616.1. The player who would be dealt 4 damage chooses whether it is doubled or lowered
/// first. 3 damage is only lowered once it has been doubled, so nobody is asked.
#[test]
fn the_damaged_player_orders_the_limit_against_a_doubler() {
    for doubled_first in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let limit = arrives(&mut g, me, &PRESENCE);
        let doubler = arrives(&mut g, me, &DOUBLER);
        let before = life(&g, them);
        casts(&mut g, &BOLT, Opt::Player(them));
        let d = g.current();
        assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, them));
        answers(
            &mut g,
            Opt::Object(if doubled_first { doubler } else { limit }),
        );
        g.current();
        let dealt = if doubled_first { 3 } else { 6 };
        assert_eq!(life(&g, them), before - dealt);
        casts(&mut g, &SMALL_SPITE, Opt::Player(them));
        g.current();
        assert_eq!(life(&g, them), before - dealt - 3);
    }
}

/// The order of two replacements can matter only while a permanent has one, so a spell that deals
/// damage resolves on a copy of the state, to be able to stop and ask, only then: not while the cards
/// wait in a library.
#[test]
fn a_spell_resolves_on_a_copy_only_while_a_replacement_is_in_play() {
    for in_play in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        if in_play {
            arrives(&mut g, me, &DOUBLER);
        }
        let copies = g.x.counts.state_copies;
        casts(&mut g, &BOLT, Opt::Player(them));
        assert_eq!(g.x.counts.state_copies > copies, in_play);
    }
}

/// Each source deals up to the limit, though together they deal more.
#[test]
fn the_limit_is_of_each_source() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    arrives(&mut g, me, &PRESENCE);
    for player in [me, them] {
        arrives(&mut g, player, &GOLEM);
        arrives(&mut g, player, &RED);
    }
    let before = life(&g, them);
    casts(&mut g, &GANG, Opt::Player(them));
    assert_eq!(life(&g, them), before - 8);
}

/// The controller of a red spell is dealt its damage, though it can't be prevented, and the spell
/// still deals it: its lifelink gives as much life back. A blue spell deals its damage to the player it
/// is aimed at.
#[test]
fn a_spell_of_the_chosen_color_damages_its_controller() {
    for (spell, mine, theirs) in [(&BOLT, 0, 0), (&SPITE, -4, 0), (&BLUE_BOLT, 0, -4)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        judges(&mut g, them);
        let before = (life(&g, me), life(&g, them));
        casts(&mut g, spell, Opt::Player(them));
        g.current();
        let after = (life(&g, me), life(&g, them));
        assert_eq!(
            after,
            (before.0 + mine, before.1 + theirs),
            "{}",
            spell.name
        );
    }
}

/// Damage to that player's planeswalker or creature stays, and so does the damage that a player's own
/// spell would deal them, once and without a question, also where both players judge red spells.
#[test]
fn only_damage_to_the_player_from_another_players_spell_moves() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    judges(&mut g, them);
    judges(&mut g, me);
    let walker = arrives(&mut g, them, &WALKER);
    casts(&mut g, &BOLT, Opt::Object(walker));
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 3);
    let before = (life(&g, me), life(&g, them));
    casts(&mut g, &SPITE, Opt::Player(me));
    g.current();
    assert_eq!((life(&g, me), life(&g, them)), (before.0 - 4, before.1));
    casts(&mut g, &SPITE, Opt::Player(them));
    g.current();
    assert_eq!((life(&g, me), life(&g, them)), (before.0 - 8, before.1));
}

/// A red creature deals no damage to another red one, nor does one that is red and blue. Colorless
/// creatures share no color, and a creature may damage itself.
#[test]
fn creatures_that_share_a_color_deal_each_other_no_damage() {
    for (from, to, dealt) in [
        (&RED, &RED, 0),
        (&GOLD, &RED, 0),
        (&BLUE, &GOLD, 0),
        (&BLUE, &RED, 2),
        (&GOLEM, &GOLEM, 2),
        (&RED, &GOLEM, 2),
    ] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        arrives(&mut g, me, &PLANS);
        let (from, to) = (arrives(&mut g, me, from), arrives(&mut g, them, to));
        let source = g.s.object_ref(from);
        deals(&mut g, source, to, 2);
        assert_eq!(g.s.object(to).damage(), dealt);
        deals(&mut g, source, from, 2);
        assert_eq!(g.s.object(from).damage(), 2);
    }
}

/// See CR 608.2h: a red creature that its ability sacrificed is still the red creature that deals the
/// damage. The card it is in the graveyard is no creature.
#[test]
fn a_creature_that_has_left_has_the_colors_it_last_had() {
    for (to, dealt) in [(&RED, 0), (&BLUE, 2)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        arrives(&mut g, me, &PLANS);
        let (from, to) = (arrives(&mut g, me, &MARTYR), arrives(&mut g, them, to));
        g.pick(Opt::Activate {
            slot: from,
            ability: ObjectAbility::own(0),
        });
        answers(&mut g, Opt::Object(to));
        g.pass_both();
        assert_eq!(g.s.object(from).zone(), Zone::Graveyard);
        assert_eq!(g.s.object(to).damage(), dealt);
        let card = g.s.object_ref(from);
        deals(&mut g, card, to, 2);
        assert_eq!(g.s.object(to).damage(), dealt + 2);
    }
}
