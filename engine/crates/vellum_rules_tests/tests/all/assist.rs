//! Assist ([CR 702.132a]): "the player you chose may pay for any amount of the generic mana in the
//! spell's total cost". The four-seat cases are in `multiplayer::leave_questions::assist`.
//!
//! [CR 702.132a]: https://yawgatog.com/resources/magic-rules/#R702132a

use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, Cost, CostPart, Face, ManaColor, ManaSet, Players, Purpose, RuleChange, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::layout::Number as _;
use crate::facade::profile::Payment;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, DecisionKind, Decklist, Opt, Outcome, Profile, Replay, Small, StallReason, Step,
    next,
};
use vellum_card::effect::build::{gain_flashback, gain_life, target, you};
use vellum_card::{
    Amount, CardDef, CastingOption, Effect, SpellCost, TargetKind, TargetSpec, card, mana,
};
use vellum_kernel::Misfit;

const fn assisted(cost: &str, abilities: &'static [Ability]) -> Face {
    Face {
        cost: mana(cost),
        has_mana_cost: true,
        types: Types::SORCERY,
        casting: &[CastingOption::Assist],
        abilities,
        ..Face::EMPTY
    }
}

static GAINS: &[Ability] = &[Ability::spell().effect(&gain_life(you(), 1))];
static SPELL: CardDef = card("Test Assisted", &[assisted("{3}{G}", GAINS)]);
static COLORED: CardDef = card("Test Colored", &[assisted("{G}{G}", GAINS)]);
static LARGE_X: CardDef = card(
    "Test Assisted X",
    &[assisted(
        "{X}{G}",
        &[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::X,
        })],
    )],
);
static FOREST: CardDef = card(
    "Test Forest",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);
static TREASURE: CardDef = card(
    "Test Treasure",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::any_color(1),
        )])],
);
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
            ManaSet::any_color(1),
        )])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        cost: mana("{1}{G}"),
        has_mana_cost: true,
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);
static TAX: CardDef = card(
    "Test Tax",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Any,
            SpellCost::More(2),
        ))])],
);
/// A creature with "Spells cost {1} more to cast." or "{1} less".
const fn pricing(abilities: &'static [Ability]) -> Face {
    Face {
        cost: mana("{1}{G}"),
        has_mana_cost: true,
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities,
        ..Face::EMPTY
    }
}
static TAXING: CardDef = card(
    "Test Taxing Bear",
    &[pricing(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Any,
        SpellCost::More(1),
    ))])],
);
static CHEAP: CardDef = card(
    "Test Cheap Bear",
    &[pricing(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Any,
        SpellCost::Less(1),
    ))])],
);
static CASCADER: CardDef = card(
    "Test Cascader",
    &[Face {
        cost: mana("{5}"),
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::cascade()],
        ..Face::EMPTY
    }],
);
/// "Target card in your graveyard gains flashback until end of turn."
static RECALL: CardDef = card(
    "Test Recall",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)])
            .effect(&gain_flashback(target()))],
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[
    &SPELL, &COLORED, &LARGE_X, &FOREST, &TREASURE, &ALTAR, &BEAR, &TAX, &TAXING, &CHEAP,
    &CASCADER, &RECALL,
]);
const DECK: &Decklist = &[
    (4, "Test Assisted"),
    (4, "Test Colored"),
    (4, "Test Assisted X"),
    (28, "Test Forest"),
    (8, "Test Treasure"),
    (4, "Test Altar"),
    (4, "Test Bear"),
    (4, "Test Tax"),
    (4, "Test Taxing Bear"),
    (4, "Test Cheap Bear"),
    (1, "Test Cascader"),
    (1, "Test Recall"),
];

/// A game in which the caster has `mine` Forests and the other player `theirs`.
fn game(mine: usize, theirs: usize, profile: Profile) -> Game {
    let mut g = Game::with(&CARDS, DECK, profile);
    for (player, lands) in [(g.me, mine), (g.them, theirs)] {
        for _ in 0..lands {
            g.give(player, "Test Forest", Zone::Battlefield);
        }
    }
    g
}

/// The numbers the open question offers.
fn numbers(g: &mut Game) -> Vec<u8> {
    let d = g.decide();
    (d.candidates.options())
        .filter_map(|o| match o {
            Opt::Number(n) => Some(n),
            _ => None,
        })
        .collect()
}

fn asked(g: &mut Game) -> (Purpose, Seat) {
    let d = g.decide();
    (d.prompt.purpose, d.player)
}

fn tapped(g: &Game, player: Seat) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.controller(slot) == player && g.s.object(slot).is_tapped())
        .count()
}

fn life(g: &Game, player: Seat) -> i64 {
    g.s.player(player).life().to_i64()
}

fn on_stack(g: &Game, slot: Slot) -> bool {
    g.s.object(slot).zone() == Zone::Stack
}

/// The other player pays all of the generic mana, and the caster the colored symbol.
#[test]
fn the_helper_pays_all_of_the_generic_mana() {
    let mut g = game(1, 4, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    assert!(g.offers_cast(spell));
    // The only player who could help, and the caster can't pay alone: nothing to choose.
    g.pick(cast(spell));
    assert_eq!(asked(&mut g), (Purpose::AssistPay, them));
    assert_eq!(numbers(&mut g), [0, 1, 2, 3]);
    g.pick(Opt::Number(3));
    assert_eq!((tapped(&g, me), tapped(&g, them)), (1, 3));
    assert!(on_stack(&g, spell));
    assert_eq!(g.s.turn().priority(), me);
    g.pass_both();
    assert_eq!((life(&g, me), life(&g, them)), (21, 20));
}

/// The caster pays what the other player leaves.
#[test]
fn the_caster_pays_the_rest() {
    let mut g = game(3, 4, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Number(2));
    assert_eq!((tapped(&g, me), tapped(&g, them)), (2, 2));
    assert!(on_stack(&g, spell));
}

/// A caster who can pay alone may choose nobody, and need not take what is offered.
#[test]
fn a_caster_with_the_mana_may_choose_nobody() {
    let mut g = game(4, 4, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    let d = g.decide();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::AssistHelper, me));
    let offered: Vec<_> = d.candidates.options().collect();
    assert_eq!(offered, [Opt::Done, Opt::Player(them)]);
    g.pick(Opt::Done);
    assert_eq!((tapped(&g, me), tapped(&g, them)), (4, 0));

    let mut g = game(4, 4, Profile::EXACT);
    let spell = g.give(g.me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    let them = g.them;
    g.pick(Opt::Player(them));
    // Paying nothing leaves the whole cost to a caster who has it.
    g.pick(Opt::Number(0));
    assert_eq!((tapped(&g, g.me), tapped(&g, them)), (4, 0));
    assert!(on_stack(&g, spell));
}

/// Nobody helps with a cost of colored mana alone, or with the colored part of another.
#[test]
fn colored_mana_is_the_casters_alone() {
    let mut g = game(1, 4, Profile::EXACT);
    let spell = g.give(g.me, "Test Colored", Zone::Hand);
    assert!(!g.offers_cast(spell));

    let mut g = game(2, 4, Profile::EXACT);
    let spell = g.give(g.me, "Test Colored", Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.current().kind, DecisionKind::Priority, "nothing is asked");
    assert!(on_stack(&g, spell));

    let mut g = game(0, 8, Profile::EXACT);
    let spell = g.give(g.me, "Test Assisted", Zone::Hand);
    assert!(!g.offers_cast(spell), "no green mana");
}

/// An increase of the total cost is generic mana that the other player may pay too.
#[test]
fn a_cost_increase_raises_the_limit() {
    let mut g = game(2, 9, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Tax", Zone::Battlefield);
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(numbers(&mut g), [0, 1, 2, 3, 4, 5]);
    g.pick(Opt::Number(5));
    assert_eq!((tapped(&g, me), tapped(&g, g.them)), (1, 5));

    let mut g = game(2, 1, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Tax", Zone::Battlefield);
    let spell = g.give(me, "Test Colored", Zone::Hand);
    assert!(!g.offers_cast(spell), "one mana short");
    g.give(g.them, "Test Forest", Zone::Battlefield);
    g.pick(cast(spell));
    assert_eq!(numbers(&mut g), [0, 1, 2]);
}

/// A player with no mana is no help: the spell is not offered, or nobody is asked.
#[test]
fn a_helper_with_no_mana_is_not_asked() {
    let mut g = game(3, 0, Profile::EXACT);
    let spell = g.give(g.me, "Test Assisted", Zone::Hand);
    assert!(!g.offers_cast(spell));
    g.give(g.me, "Test Forest", Zone::Battlefield);
    g.pick(cast(spell));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(on_stack(&g, spell));
}

/// The largest X counts what the other player could pay. With X 0 there is nothing to ask them.
#[test]
fn x_counts_the_helpers_mana() {
    let mut g = game(3, 2, Profile::EXACT);
    let me = g.me;
    let spell = g.give(me, "Test Assisted X", Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(numbers(&mut g), [0, 1, 2, 3, 4]);
    g.pick(Opt::Number(4));
    assert_eq!(numbers(&mut g), [0, 1, 2]);
    g.pick(Opt::Number(2));
    assert_eq!((tapped(&g, me), tapped(&g, g.them)), (3, 2));
    g.pass_both();
    assert_eq!(life(&g, me), 24);

    let mut g = game(1, 2, Profile::EXACT);
    let spell = g.give(g.me, "Test Assisted X", Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Number(0));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(on_stack(&g, spell));
}

/// Too little help undoes the cast (see CR 734.1): the card is in its caster's hand, no permanent is
/// tapped, and the caster has priority. The same cast is not offered again until somebody passes or
/// the caster has more mana.
#[test]
fn too_little_help_undoes_the_cast() {
    let mut g = game(2, 4, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    let forest = g.give(me, "Test Forest", Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Number(1));
    assert_eq!(g.s.object(spell).zone(), Zone::Hand);
    assert!(g.s.stack().is_empty());
    assert_eq!((tapped(&g, me), tapped(&g, them)), (0, 0));
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, me));
    assert!(!g.offers_cast(spell), "just undone");
    // One more land is more mana.
    g.pick(Opt::PlayLand(forest));
    assert!(g.offers_cast(spell));
}

/// A pass by any player lets the caster ask again.
#[test]
fn a_pass_lets_the_same_cast_be_offered_again() {
    let mut g = game(2, 4, Profile::EXACT);
    let spell = g.give(g.me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Number(0));
    assert!(g.s.undone_assist(spell).is_some());
    g.pick(Opt::Pass);
    assert!(g.s.undone_assist(spell).is_none());
}

/// A cast that its caster can pay for alone, at a smaller X, is still offered after one was undone,
/// without the help.
#[test]
fn an_undone_x_is_offered_again_without_help() {
    let mut g = game(2, 4, Profile::EXACT);
    let spell = g.give(g.me, "Test Assisted X", Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(numbers(&mut g), [0, 1, 2, 3, 4, 5]);
    g.pick(Opt::Number(5));
    g.pick(Opt::Number(0));
    assert_eq!(g.s.object(spell).zone(), Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(numbers(&mut g), [0, 1]);
    g.pick(Opt::Number(1));
    assert_eq!(g.current().kind, DecisionKind::Priority, "nobody is asked");
    assert!(on_stack(&g, spell));
}

/// The other player pays with a mana ability that sacrifices its source, or another permanent.
#[test]
fn the_helper_may_sacrifice_for_mana() {
    let mut g = game(1, 0, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for _ in 0..3 {
        g.give(them, "Test Treasure", Zone::Battlefield);
    }
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Number(3));
    assert!(on_stack(&g, spell));
    assert_eq!(g.s.in_zone(Zone::Graveyard).count(), 3);

    let mut g = game(2, 1, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(them, "Test Altar", Zone::Battlefield);
    let bear = g.give(them, "Test Bear", Zone::Battlefield);
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(numbers(&mut g), [0, 1, 2]);
    g.pick(Opt::Number(2));
    // Their own payment asks them alone.
    while !matches!(g.current().kind, DecisionKind::Priority) {
        let d = g.decide();
        assert_eq!(d.player, them, "{d:?}");
        g.choose(crate::facade::Choice(0));
    }
    assert!(on_stack(&g, spell));
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(tapped(&g, me), 2);
}

/// Under the manual profile the other player taps their own sources, and then the caster does.
#[test]
fn each_player_pays_their_part_by_hand() {
    let mut g = game(
        1,
        3,
        Profile {
            payment: Payment::Manual,
            ..Profile::EXACT
        },
    );
    let (me, them) = (g.me, g.them);
    // Two kinds of source each, so that each payment is a choice.
    for player in [me, them] {
        g.give(player, "Test Treasure", Zone::Battlefield);
    }
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(asked(&mut g), (Purpose::AssistPay, them));
    g.pick(Opt::Number(2));
    let mut payers = Vec::new();
    for _ in 0..12 {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            break;
        }
        assert_eq!(d.kind, DecisionKind::ManaPayment);
        payers.push(d.player);
        g.choose(crate::facade::Choice(0));
    }
    payers.dedup();
    assert_eq!(payers, [them, me]);
    assert!(on_stack(&g, spell));
}

/// Floating mana of the other player pays, and what they keep stays in their pool.
#[test]
fn the_helpers_floating_mana_pays() {
    let mut g = game(1, 0, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let _ = g.s.add_mana(them, None, ManaColor::Red, 4).unwrap();
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(numbers(&mut g), [0, 1, 2, 3], "never the green symbol");
    g.pick(Opt::Number(3));
    assert!(on_stack(&g, spell));
    assert_eq!(g.s.player(them).mana()[ManaColor::Red], 1);
}

/// The human who casts is asked whom to ask, though only one player could help.
#[test]
fn a_human_chooses_the_only_helper() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Forest", Zone::Battlefield);
    for _ in 0..3 {
        g.give(them, "Test Forest", Zone::Battlefield);
    }
    let mut profile = Profile::EXACT;
    profile.asks_targets.insert(me);
    g.s.set_profile(profile);
    let spell = g.give(me, "Test Assisted", Zone::Hand);
    let d = g.decide();
    let choice = index_of(&d, cast(spell)).unwrap();
    crate::facade::apply(&mut g.s, &g.t, &mut g.x, &mut crate::facade::Replay, choice);
    let d = g.decide();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::AssistHelper, me));
    assert_eq!(
        d.candidates.options().collect::<Vec<_>>(),
        [Opt::Player(them)]
    );
}

/// The total cost is locked in before the other player pays (see CR 601.2f), so what a sacrifice for
/// their mana does to it changes nothing.
#[test]
fn a_sacrifice_for_the_payment_leaves_the_total_cost() {
    // The creature raises every cost by {1}, or lowers it.
    for (creature, most, mine) in [("Test Taxing Bear", 4, 1), ("Test Cheap Bear", 2, 1)] {
        let mut g = game(4, 0, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        g.give(them, "Test Altar", Zone::Battlefield);
        g.give(them, creature, Zone::Battlefield);
        for _ in 1..most {
            g.give(them, "Test Forest", Zone::Battlefield);
        }
        let spell = g.give(me, "Test Assisted", Zone::Hand);
        g.pick(cast(spell));
        if g.current().prompt.purpose == Purpose::AssistHelper {
            g.pick(Opt::Player(them));
        }
        g.pick(Opt::Number(most));
        while g.current().kind != DecisionKind::Priority {
            g.choose(crate::facade::Choice(0));
        }
        assert!(on_stack(&g, spell));
        assert_eq!(tapped(&g, me), mine, "{creature}");
    }
}

/// An offer made as an ability resolves counts the other player's help, for a card in exile too. Too
/// little help undoes the cast as if it had never been begun, and cascade goes on without it.
#[test]
fn a_cast_offered_by_a_resolving_ability_may_be_helped_or_undone() {
    for paid in [0, 2] {
        let mut g = game(7, 2, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        g.give(me, "Test Tax", Zone::Battlefield);
        let cascader = g.give(me, "Test Cascader", Zone::Hand);
        let spell = g.on_top(me, "Test Assisted");
        g.pick(cast(cascader));
        g.pass_both();
        assert_eq!(g.current().kind, DecisionKind::CastOffer);
        g.pick(cast(spell));
        assert_eq!(asked(&mut g), (Purpose::AssistPay, them));
        g.pick(Opt::Number(paid));
        assert_eq!(on_stack(&g, spell), paid == 2);
        assert_eq!(tapped(&g, them), usize::from(paid));
        if paid == 0 {
            assert_eq!(g.s.object(spell).zone(), Zone::Library);
            assert_eq!(g.current().kind, DecisionKind::Priority);
        }
    }
}

/// Only the larger layout keeps the game as it was before the cast, so a game in the smaller one runs
/// out of room as the cast begins, and goes on in the larger.
#[test]
fn a_cast_from_a_graveyard_that_may_be_undone_widens_the_game() {
    let mut g = game(1, 3, Profile::EXACT);
    let me = g.me;
    let recall = g.give(me, "Test Recall", Zone::Hand);
    let spell = g.give(me, "Test Assisted", Zone::Graveyard);
    g.pick(cast(recall));
    g.pass_both();
    assert!(g.offers_cast(spell));
    let mut wide = g.s.widen();
    g.pick(cast(spell));
    let over = next(&mut g.s, &g.t, &mut g.x, &mut Replay);
    assert_eq!(
        over,
        Step::Over(Outcome::Stalled(StallReason::Capacity)),
        "the session goes on in the larger layout"
    );
    wide.keep_before_cast().unwrap();
    assert_eq!(wide.try_relayout::<Small>(&g.t), Err(Misfit::BeforeCast));
}
