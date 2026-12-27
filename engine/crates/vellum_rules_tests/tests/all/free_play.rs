//! A permission to play cards from exile without paying their mana costs, as Mind's Desire and
//! Urza, Lord High Artificer give: a spell cast for free with X at zero, a land played from
//! exile with the turn's land play, and the permission's end with the turn. And an instruction to
//! play any number of exiled cards as it resolves, as Gix, Yawgmoth Praetor's does.

use vellum_card::effect::build::{
    cast_if_able_free, choose, destroy, exile, hand_of, may_play_any_number_free, permit_cast,
    sequence, target, target_player, those, top_of_library, you,
};
use vellum_card::{
    Amount, CastTerms, Cost, CostPart, CounterKind, Duration, Effect, ManaColor, Objects, Prompt,
    Purpose, RuleChange, SpellCost, TargetSpec,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Ability, CardDef, Face, ManaCost, Players, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{ManaPool, TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "Until end of turn, you may play those cards without paying their mana costs."
const PLAY_FREE: Effect = permit_cast(
    you(),
    those(),
    Duration::EndOfTurn,
    CastTerms::PLAIN.played().free(),
);

/// "Exile the top card of your library. Until end of turn, you may play that card without
/// paying its mana cost."
const DESIRE_ONE: Effect = sequence(&[exile(top_of_library(&Players::You, 1)), PLAY_FREE]);

/// The same for the top two cards: one permission for a set of cards.
const DESIRE_TWO: Effect = sequence(&[exile(top_of_library(&Players::You, 2)), PLAY_FREE]);

/// A sorcery of {W} that exiles the top card and lets its caster play it free this turn.
static DESIRE: CardDef = CardDef {
    name: "Test Desire",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost::new(0, [1, 0, 0, 0, 0, 0]),
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&DESIRE_ONE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// The same for the top two cards.
static DOUBLE_DESIRE: CardDef = CardDef {
    name: "Test Double Desire",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost::new(0, [1, 0, 0, 0, 0, 0]),
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&DESIRE_TWO)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Exile the top three cards of target opponent's library. You may play lands and cast spells from
/// among cards exiled this way without paying their mana costs."
const RAID: Effect = sequence(&[
    exile(top_of_library(&target_player(), 3)),
    may_play_any_number_free(you(), Objects::ExiledThisWay),
]);

/// An artifact whose ability costs nothing, so it can be activated on either player's turn.
static RAIDER: CardDef = CardDef {
    name: "Test Raider",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::mana(ManaCost::NONE))
            .target(&TargetSpec::opponent())
            .effect(&RAID)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A creature of {5}{W}{W}, more than the test's one land pays for.
static GIANT: CardDef = CardDef {
    name: "Test Giant",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost::new(5, [2, 0, 0, 0, 0, 0]),
        types: Types::CREATURE,
        power: Some(7),
        toughness: Some(7),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A sorcery of {X}{W}: "Draw X cards."
static SURGE: CardDef = CardDef {
    name: "Test Surge",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost {
            x: 1,
            ..ManaCost::new(0, [1, 0, 0, 0, 0, 0])
        },
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::Draw {
            player: Players::You,
            count: Amount::X,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

const CHOOSE_VOID: Effect = sequence(&[
    choose(
        you(),
        Objects::All {
            zone: Zone::Exile,
            filter: Filter::All(&[
                Filter::Owned(&Players::EachOpponent),
                Filter::WithCounter(Some(CounterKind::Void)),
            ]),
        },
        Prompt::new(Purpose::Choose),
    ),
    PLAY_FREE,
]);

static EXILE_PLAYER: CardDef = CardDef {
    name: "Test Exile Player",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(2),
        abilities: &[
            Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
                .effect(&CHOOSE_VOID),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DESIRE,
    &DOUBLE_DESIRE,
    &GIANT,
    &SURGE,
    &EXILE_PLAYER,
    &RAIDER,
    &super::replace::VOID,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Desire"),
    (2, "Test Double Desire"),
    (3, "Test Giant"),
    (3, "Test Surge"),
    (2, "Test Exile Player"),
    (2, "Test Raider"),
    (2, "Test Void"),
];

/// A game in `me`'s precombat main phase in which they cast `desire` with their one land,
/// with the cards named in `top` on top of their library, the first named on top, and the
/// spell resolved: the cards named are in exile under its permission.
fn desired(desire: &CardDef, top: &[&str]) -> (Game, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, desire.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let mut exiled: Vec<Slot> = top.iter().rev().map(|name| g.on_top(g.me, name)).collect();
    exiled.reverse();
    g.pick(cast(spell));
    g.pass_both();
    for &slot in &exiled {
        assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    }
    (g, exiled)
}

fn offers_land(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), Opt::PlayLand(slot)).is_some()
}

#[test]
fn a_permitted_card_is_cast_from_exile_without_paying_its_mana_cost() {
    let (mut g, exiled) = desired(&DESIRE, &[GIANT.name]);
    let giant = exiled[0];
    // The one land paid for the permission's spell, so nothing pays the giant's {5}{W}{W}.
    g.pick(cast(giant));
    assert_eq!(g.s.stack()[0].x, 0);
    g.pass_both();
    assert_eq!(g.s.object(giant).zone(), Zone::Battlefield);
}

#[test]
fn a_spell_cast_free_from_exile_has_x_zero() {
    let (mut g, exiled) = desired(&DESIRE, &[SURGE.name]);
    let surge = exiled[0];
    let hand =
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count();
    // CR 107.3b: the only legal choice for X is 0, so no value is asked for.
    g.pick(cast(surge));
    assert_eq!(g.s.stack()[0].x, 0);
    g.pass_both();
    assert_eq!(g.s.object(surge).zone(), Zone::Graveyard);
    let after =
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count();
    assert_eq!(after, hand, "X was zero, so the spell drew nothing");
}

#[test]
fn a_permitted_land_is_played_from_exile_with_the_land_play() {
    let (mut g, exiled) = desired(&DESIRE, &[LAND.name]);
    let land = exiled[0];
    assert_eq!(g.s.player(g.me).lands_played(), 0);
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(g.me).lands_played(), 1);
    assert_eq!(g.s.controller(land), g.me);
}

#[test]
fn a_permitted_land_is_played_only_at_land_timing() {
    let (mut g, exiled) = desired(&DESIRE, &[LAND.name]);
    let land = exiled[0];
    assert!(offers_land(&mut g, land));
    // Not in combat, nor with a land already played this turn.
    g.at(g.me, TurnStep::BeginningOfCombat);
    assert!(!offers_land(&mut g, land));
    g.main(g.me);
    g.s.board().set_lands_played(g.me, 1);
    assert!(!offers_land(&mut g, land));
    // Nor by casting it: a land is only played (CR 305.9).
    g.s.board().set_lands_played(g.me, 0);
    assert!(!g.offers_cast(land));
    assert!(offers_land(&mut g, land));
}

#[test]
fn the_permission_ends_with_the_turn_and_the_card_stays_exiled() {
    let (mut g, exiled) = desired(&DESIRE, &[GIANT.name]);
    let giant = exiled[0];
    assert!(g.offers_cast(giant));
    let turn = g.s.turn().number();
    for _ in 0..60 {
        if g.s.turn().number() != turn {
            break;
        }
        g.decide();
        if g.s.turn().number() != turn {
            break;
        }
        g.choose(Choice(0));
    }
    assert_ne!(g.s.turn().number(), turn, "the test reached the next turn");
    assert_eq!(g.s.object(giant).zone(), Zone::Exile);
    assert!(g.s.cast_permissions().next().is_none());
    g.main(g.me);
    assert!(!g.offers_cast(giant));
}

#[test]
fn one_permission_lets_each_of_several_exiled_cards_be_played() {
    let (mut g, exiled) = desired(&DOUBLE_DESIRE, &[LAND.name, GIANT.name]);
    let (land, giant) = (exiled[0], exiled[1]);
    assert!(g.offers_cast(giant));
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    g.pick(cast(giant));
    g.pass_both();
    assert_eq!(g.s.object(giant).zone(), Zone::Battlefield);
}

fn choose_exiled_card(card: Option<&str>) -> (Game, Option<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, EXILE_PLAYER.name, Zone::Battlefield);
    let eligible = card.map(|name| {
        let card = g.give(g.them, name, Zone::Exile);
        let current = g.s.current(g.s.object_ref(card)).unwrap();
        g.s.add_counters(current, CounterKind::Void, 1, false)
            .unwrap();
        card
    });
    g.give(g.them, GIANT.name, Zone::Exile); // No void counter.
    let own = g.give(g.me, GIANT.name, Zone::Exile);
    let current = g.s.current(g.s.object_ref(own)).unwrap();
    g.s.add_counters(current, CounterKind::Void, 1, false)
        .unwrap();
    g.pick(Opt::Activate {
        slot,
        ability: vellum_card::ObjectAbility::own(0),
    });
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    assert!(!g.offers_cast(own));
    (g, eligible)
}

#[test]
fn choosing_an_exiled_card_with_a_counter_and_no_candidates_does_nothing() {
    let (g, _) = choose_exiled_card(None);
    assert!(g.s.cast_permissions().next().is_none());
}

#[test]
fn choosing_an_opponents_exiled_card_with_a_counter_lets_it_be_played_free() {
    let (mut g, land) = choose_exiled_card(Some(LAND.name));
    let land = land.unwrap();
    g.at(g.me, TurnStep::BeginningOfCombat);
    assert!(!offers_land(&mut g, land));
    g.main(g.me);
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(land), g.me);

    let (mut g, surge) = choose_exiled_card(Some(SURGE.name));
    let surge = surge.unwrap();
    g.at(g.me, TurnStep::BeginningOfCombat);
    assert!(!g.offers_cast(surge));
    g.main(g.me);
    g.pick(cast(surge));
    assert_eq!(g.s.stack()[0].x, 0);
    g.pass_both();
    assert_eq!(g.s.object(surge).zone(), Zone::Graveyard);
}

#[test]
fn choosing_an_exiled_card_with_a_counter_renders_its_permission() {
    let text = vellum_card_text::render(&EXILE_PLAYER);
    assert!(text.contains("Choose an exiled card an opponent owns with a void counter on it. You may play it this turn without paying its mana cost."), "{text}");
}

#[test]
fn exile_counters_follow_a_spell_as_it_leaves_the_stack() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, super::replace::VOID.name, Zone::Battlefield);
    g.give(g.them, LAND.name, Zone::Battlefield);
    let spell = g.give(g.them, DESIRE.name, Zone::Hand);
    g.main(g.them);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
    assert_eq!(g.s.counters_of(spell, CounterKind::Void), 1);
}

/// A game in which `me` resolves a raider's ability in their own or the opponent's turn, exiling the cards
/// named in `top`, the first named on top, from the opponent's library. The state shows what the
/// resolution did only once its last question is answered.
fn raided(own_turn: bool, top: [&str; 3]) -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, RAIDER.name, Zone::Battlefield);
    let mut exiled = [2, 1, 0].map(|i: usize| g.on_top(g.them, top[i]));
    exiled.reverse();
    if !own_turn {
        g.main(g.them);
        g.s.board().set_priority(g.me);
    }
    let ability = vellum_card::ObjectAbility::own(0);
    g.pick(Opt::Activate { slot, ability });
    if g.current().kind == DecisionKind::Target {
        g.choose(Choice(0));
    }
    g.pass_both();
    (g, exiled)
}

#[test]
fn a_resolving_effect_plays_one_land_and_casts_spells_one_after_another() {
    let (mut g, [first, second, giant]) = raided(true, [LAND.name, LAND.name, GIANT.name]);
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    assert!(offers_land(&mut g, first) && offers_land(&mut g, second));
    g.pick(Opt::PlayLand(first));
    // The offer goes on in the same resolution, without the second land: the turn's one land
    // play is used (CR 305.2).
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    assert!(!offers_land(&mut g, second));
    g.pick(cast(giant));
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(first), g.me, "the opponent only owns it");
    assert_eq!(g.s.player(g.me).lands_played(), 1);
    g.pass_both();
    assert_eq!(g.s.object(giant).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(giant), g.me);
    assert_eq!(g.s.object(second).zone(), Zone::Exile);
}

#[test]
fn a_resolving_effect_plays_no_land_in_an_opponents_turn() {
    let (mut g, [land, giant, surge]) = raided(false, [LAND.name, GIANT.name, SURGE.name]);
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    assert!(!offers_land(&mut g, land));
    // CR 107.3b: X is 0 in a spell cast without paying its mana cost.
    g.pick(cast(surge));
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    g.pick(cast(giant));
    assert_ne!(g.current().kind, DecisionKind::CastOffer);
    assert_eq!(g.s.stack().len(), 2);
    assert!(g.s.stack().iter().all(|spell| spell.x == 0));
    assert_eq!(g.s.object(land).zone(), Zone::Exile);
}

#[test]
fn cards_not_played_as_the_effect_resolves_cannot_be_played_later() {
    let (mut g, [land, giant, _]) = raided(true, [LAND.name, GIANT.name, GIANT.name]);
    g.pick(Opt::Pass);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(!offers_land(&mut g, land));
    assert!(!g.offers_cast(giant));
    assert_eq!(g.s.object(land).zone(), Zone::Exile);
}

/// "{0}: You cast a card from your hand without paying its mana cost if able."
static EVOKER: CardDef = vellum_card::card(
    "Test Evoker",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::NONE)
            .effect(&cast_if_able_free(you(), hand_of(&Players::You)))],
        ..Face::EMPTY
    }],
);
/// "Spells cost {1} more to cast."
static TAX: CardDef = vellum_card::card(
    "Test Tax",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::rule_change(
            &const { RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::More(1)) },
        )],
        ..Face::EMPTY
    }],
);
/// "Destroy target creature", in tests with no creature on the battlefield.
static AIMLESS: CardDef = vellum_card::card(
    "Test Aimless",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))],
        ..Face::EMPTY
    }],
);
/// "As an additional cost to cast this spell, pay {1} or sacrifice a creature."
static TOLL: CardDef = vellum_card::card(
    "Test Toll",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        additional_cost: &[CostPart::OneOf(&[
            Cost::mana(ManaCost::generic(1)),
            Cost::part(&CostPart::sacrifice(Filter::Types(Types::CREATURE))),
        ])],
        ..Face::EMPTY
    }],
);
static FORCED: CardTable = CardTable::new(&[&LAND, &GIANT, &SURGE, &EVOKER, &TAX, &AIMLESS, &TOLL]);
const FORCED_DECK: &Decklist = &[
    (30, LAND.name),
    (4, GIANT.name),
    (4, SURGE.name),
    (4, EVOKER.name),
    (4, TAX.name),
    (4, AIMLESS.name),
    (4, TOLL.name),
];

/// A game in which `me` resolves an evoker's ability with the cards named in `hand`, and `mana`
/// colorless mana unspent, after `with` entered under their control.
fn evoked(hand: &[&str], with: &[&str], mana: u8) -> (Game, Vec<Slot>) {
    let mut g = Game::with(&FORCED, FORCED_DECK, Profile::EXACT);
    let slot = g.give(g.me, EVOKER.name, Zone::Battlefield);
    for name in with {
        g.give(g.me, name, Zone::Battlefield);
    }
    let cards = hand.iter().map(|name| g.give(g.me, name, Zone::Hand));
    let cards: Vec<Slot> = cards.collect();
    let mut pool = ManaPool::default();
    pool[ManaColor::Colorless] = mana;
    g.s.board().set_mana(g.me, pool);
    let ability = vellum_card::ObjectAbility::own(0);
    g.pick(Opt::Activate { slot, ability });
    g.pass_both();
    (g, cards)
}

#[test]
fn a_cast_if_able_offers_no_way_to_decline() {
    let (g, cards) = evoked(&[GIANT.name], &[], 0);
    // The one way to cast it is taken unasked, and players get priority once it is on the stack.
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Stack);
    assert!(!g.is_paused());

    let (mut g, cards) = evoked(&[GIANT.name, SURGE.name], &[], 0);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::CastOffer);
    assert_eq!(index_of(&d, Opt::Pass), None);
    g.pick(cast(cards[1]));
    assert_eq!(g.s.stack()[0].x, 0);
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Hand);
}

#[test]
fn a_card_that_cannot_be_cast_stays_in_the_hand_unasked() {
    for hand in [&[AIMLESS.name][..], &[LAND.name], &[]] {
        let (mut g, cards) = evoked(hand, &[], 0);
        assert_eq!(g.current().kind, DecisionKind::Priority, "{hand:?}");
        assert!(g.s.stack().is_empty());
        assert!(cards.iter().all(|&c| g.s.object(c).zone() == Zone::Hand));
    }
}

/// CR 118.3c: "Activating mana abilities is not mandatory, even if paying a cost is."
#[test]
fn a_tax_that_needs_a_mana_ability_may_be_declined() {
    let (mut g, cards) = evoked(&[GIANT.name], &[TAX.name, LAND.name], 0);
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    assert!(index_of(&g.current(), cast(cards[0])).is_some());
    g.pick(Opt::Pass);
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Hand);

    // Unspent mana pays it, so it must be cast. How to pay is still the player's choice.
    let (mut g, cards) = evoked(&[GIANT.name], &[TAX.name, LAND.name], 1);
    let d = g.current();
    assert_ne!(d.kind, DecisionKind::CastOffer, "{d:?}");
    assert_eq!(index_of(&d, Opt::Pass), None, "{d:?}");
    if g.is_paused() {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Stack);
}

#[test]
fn a_choice_of_costs_must_be_paid_only_where_it_needs_no_mana_ability() {
    let (mut g, cards) = evoked(&[TOLL.name], &[LAND.name], 0);
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    g.pick(Opt::Pass);
    assert_eq!(g.s.object(cards[0]).zone(), Zone::Hand);

    // A creature to sacrifice, or unspent mana, leaves no way to decline.
    for (with, mana) in [(&[LAND.name, GIANT.name][..], 0), (&[LAND.name], 1)] {
        let (mut g, cards) = evoked(&[TOLL.name], with, mana);
        assert_eq!(index_of(&g.current(), Opt::Pass), None, "{with:?}");
        assert_ne!(g.s.object(cards[0]).zone(), Zone::Graveyard);
    }
}
