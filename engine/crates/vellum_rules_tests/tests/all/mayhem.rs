//! Mayhem ([CR 702.187b]): a card its owner discarded this turn is cast from the graveyard for
//! its mayhem cost, and no other card in a graveyard is.
//!
//! [CR 702.187b]: https://yawgatog.com/resources/magic-rules/#R702187b

use vellum_card::effect::build::{discard, gain_life, mill, nonland, sequence, you};
use vellum_card::{CastingKind, Cost, CostPart, RuleChange, SpellCost, Zone as CardZone};

use super::cast::{Game, cast, index_of};
use super::{LAND, begin};
use crate::Other as _;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, CostKeyword, Face, FaceIx, LayerSpec, ManaCost,
    Modification, Objects, Players, Trigger, Types,
};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::state::{State, TurnStep, Zone, ZoneKey};
use crate::facade::table::Capability;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Profile, Scratch};
use vellum_kernel::format::Format;

const MAYHEM: CastingOption = CastingOption::keyed(CostKeyword::Mayhem, ManaCost::generic(1));
const FLASHBACK: CastingOption = CastingOption::Flashback {
    cost: ManaCost::generic(2),
    parts: &[],
};

/// A 2/2 creature that costs {4}, with "Mayhem {1}".
static GOBLIN: CardDef = vellum_card::card(
    "Test Mayhem Goblin",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(4),
        power: Some(2),
        toughness: Some(2),
        casting: &[MAYHEM],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An instant that costs {4}, with "You gain 1 life." and "Mayhem {1}".
static BOLT: CardDef = vellum_card::card(
    "Test Mayhem Bolt",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::generic(4),
        casting: &[MAYHEM],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An instant that costs {4}, with "You gain 1 life.", "Mayhem {1}" and "Flashback {2}".
static BOTH: CardDef = vellum_card::card(
    "Test Mayhem Flashback",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::generic(4),
        casting: &[MAYHEM, FLASHBACK],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {0} Instant: "Discard a card, then you gain 1 life."
static OUTLET: CardDef = vellum_card::card(
    "Test Mayhem Outlet",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[
            Ability::spell().effect(&sequence(&[discard(you(), 1), gain_life(you(), 1)]))
        ])],
);

/// {0} Instant: "Mill a card."
static MILL: CardDef = vellum_card::card(
    "Test Mayhem Mill",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&mill(you(), 1))])],
);

/// An enchantment with "Discard a card: You gain 1 life." and "Whenever you discard a card, you
/// gain 1 life."
static ENGINE: CardDef = vellum_card::card(
    "Test Mayhem Engine",
    &[Face {
        types: Types::ENCHANTMENT,
        cost: ManaCost::NONE,
        abilities: &[
            Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
                .effect(&gain_life(you(), 1)),
            Ability::triggered(&Trigger::discards(Players::You)).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Each nonland card in your graveyard has mayhem. The mayhem cost is equal to its mana cost."
static GRANT: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        nonland(),
        Filter::Whose(&Players::You),
        Filter::InZone(CardZone::Graveyard),
    ])),
    condition: None,
    modifications: &[Modification::GrantMayhem],
};

/// An enchantment that grants mayhem.
static GRANTER: CardDef = vellum_card::card(
    "Test Mayhem Granter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&GRANT)])],
);

/// "Spells you cast from your graveyard cost {2} less to cast."
static DISCOUNT: CardDef = vellum_card::card(
    "Test Mayhem Discount",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::InZone(CardZone::Graveyard),
            SpellCost::Less(2),
        ))])],
);

/// "The first spell you cast from your graveyard each turn costs {2} less to cast."
static FIRST_DISCOUNT: CardDef = vellum_card::card(
    "Test Mayhem First Discount",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            Filter::InZone(CardZone::Graveyard),
            SpellCost::Less(2),
        ))])],
);

/// An instant with no mana cost: "You gain 1 life."
static COSTLESS: CardDef = vellum_card::card(
    "Test Mayhem Costless",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: false,
        ..Face::EMPTY
    }],
);

/// An instant that costs {2}: "You gain 1 life."
static GAIN: CardDef = vellum_card::card(
    "Test Mayhem Gain",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::generic(2),
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A land with mayhem without a cost.
static PLAYED: CardDef = vellum_card::card(
    "Test Mayhem Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::MAYHEM_LAND])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GOBLIN,
    &BOLT,
    &BOTH,
    &OUTLET,
    &MILL,
    &ENGINE,
    &GRANTER,
    &DISCOUNT,
    &FIRST_DISCOUNT,
    &COSTLESS,
    &GAIN,
    &PLAYED,
]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Mayhem Goblin"),
    (2, "Test Mayhem Bolt"),
    (2, "Test Mayhem Flashback"),
    (2, "Test Mayhem Outlet"),
    (2, "Test Mayhem Mill"),
    (1, "Test Mayhem Engine"),
    (1, "Test Mayhem Granter"),
    (1, "Test Mayhem Discount"),
    (1, "Test Mayhem First Discount"),
    (1, "Test Mayhem Costless"),
    (2, "Test Mayhem Gain"),
    (3, "Test Mayhem Land"),
];

/// The cast of `slot` for its mayhem cost, the one option its face lists.
const fn for_mayhem(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Whether the player with priority is offered `slot` for its mayhem cost.
fn offered(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), for_mayhem(slot)).is_some()
}

/// A game where each player has two lands, so that a {4} spell is cast only for mayhem's {1}.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, LAND.name, Zone::Battlefield);
        g.give(player, LAND.name, Zone::Battlefield);
    }
    g
}

/// Answers each decision with its first candidate until a player has priority.
fn settle(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

/// `player`, who has priority, casts and resolves the free instant `name`.
fn cast_free(g: &mut Game, player: Seat, name: &str) {
    let slot = g.give(player, name, Zone::Hand);
    g.pick(cast(slot));
    settle(g);
    g.pass_both();
    settle(g);
}

/// A game where `me` discarded their only card in hand, `name`, to a spell this turn.
fn discarded(name: &str) -> (Game, Slot) {
    let mut g = game();
    let card = g.give(g.me, name, Zone::Hand);
    let me = g.me;
    cast_free(&mut g, me, OUTLET.name);
    assert_eq!(g.s.object(card).zone(), Zone::Graveyard);
    (g, card)
}

#[test]
fn a_card_discarded_this_turn_is_cast_for_its_mayhem_cost() {
    let (mut g, goblin) = discarded(GOBLIN.name);
    assert!(g.t.can(Capability::Mayhem));
    assert!(offered(&mut g, goblin));
    assert!(castable_from_graveyard(&g.s, &g.t, g.me).contains(goblin));
    assert!(
        index_of(&g.current(), cast(goblin)).is_none(),
        "only its mayhem cost casts it from the graveyard"
    );
    g.pick(for_mayhem(goblin));
    settle(&mut g);
    assert_eq!(g.s.object(goblin).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.object(goblin).zone(), Zone::Battlefield);
}

/// The card shows its mayhem cost only while its owner may cast it for that cost.
#[test]
fn a_discarded_card_shows_its_mayhem_cost_while_it_may_be_cast() {
    let (mut g, bolt) = discarded(BOLT.name);
    let cost = |g: &Game| vellum_rules::cost_in_hand(&g.s, &g.t, bolt);
    assert_eq!(cost(&g), Some(ManaCost::generic(1).map_generic(u64::from)));
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(cost(&g), None);
}

/// A card that prints flashback too could be cast either way, so it shows its printed cost.
#[test]
fn a_card_with_another_way_out_of_the_graveyard_shows_its_printed_cost() {
    let (mut g, both) = discarded(BOTH.name);
    assert!(offered(&mut g, both));
    assert_eq!(vellum_rules::cost_in_hand(&g.s, &g.t, both), None);
}

/// An effect grants mayhem at the card's mana cost. A card that prints mayhem too is then
/// offered both costs, so it shows its printed cost.
#[test]
fn a_card_granted_mayhem_shows_the_mana_cost_it_is_cast_for() {
    for (name, shown) in [(GAIN.name, Some(ManaCost::generic(2))), (BOLT.name, None)] {
        let (mut g, card) = discarded(name);
        g.give(g.me, GRANTER.name, Zone::Battlefield);
        g.current();
        assert_eq!(
            vellum_rules::cost_in_hand(&g.s, &g.t, card),
            shown.map(|cost| cost.map_generic(u64::from)),
            "{name}"
        );
    }
}

#[test]
fn a_card_in_hand_is_not_cast_for_its_mayhem_cost() {
    let mut g = game();
    let goblin = g.give(g.me, GOBLIN.name, Zone::Hand);
    assert!(!offered(&mut g, goblin));
}

#[test]
fn a_card_discarded_last_turn_is_not_cast() {
    let (mut g, bolt) = discarded(BOLT.name);
    assert!(offered(&mut g, bolt));
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn {
        assert_eq!(g.decide().kind, DecisionKind::Priority);
        g.choose(Choice(0));
    }
    // The same player with priority and mana: only the turn differs.
    g.main(g.me);
    assert!(!offered(&mut g, bolt));
    assert!(!castable_from_graveyard(&g.s, &g.t, g.me).contains(bolt));
    assert_eq!(g.s.memos(bolt).iter().count(), 0, "the memo ended");
}

#[test]
fn a_milled_card_is_not_cast() {
    let mut g = game();
    let bolt = g.on_top(g.me, BOLT.name);
    let spell = g.give(g.me, MILL.name, Zone::Hand);
    g.pick(cast(spell));
    settle(&mut g);
    g.pass_both();
    assert_eq!(g.s.object(bolt).zone(), Zone::Graveyard);
    assert!(!offered(&mut g, bolt));
}

/// See CR 400.7: a card that left the graveyard and came back is a new object, which nobody
/// discarded.
#[test]
fn a_discarded_card_put_back_from_exile_is_not_cast() {
    let (mut g, bolt) = discarded(BOLT.name);
    assert!(offered(&mut g, bolt));
    for zone in [Zone::Exile, Zone::Graveyard] {
        (g.s.move_object(&mut Sink::off(), bolt, zone, Place::Top)).unwrap();
    }
    assert!(!offered(&mut g, bolt));
}

/// "Timing rules still apply": mayhem lets a creature card be cast only when a creature could.
#[test]
fn a_discard_on_the_opponents_turn_gives_a_creature_card_no_flash() {
    for (name, castable) in [(GOBLIN.name, false), (BOLT.name, true)] {
        let mut g = game();
        let card = g.give(g.me, name, Zone::Hand);
        let (me, them) = (g.me, g.them);
        g.main(them);
        g.s.board().set_priority(me);
        cast_free(&mut g, me, OUTLET.name);
        g.s.board().set_priority(me);
        assert_eq!(g.s.discarded_this_turn_by(card), Some(me));
        assert_eq!(offered(&mut g, card), castable, "{name}");
    }
}

#[test]
fn a_discard_to_pay_a_cost_counts() {
    let mut g = game();
    let engine = g.give(g.me, ENGINE.name, Zone::Battlefield);
    let goblin = g.give(g.me, GOBLIN.name, Zone::Hand);
    let d = g.current();
    let activation = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == engine)
        })
        .expect("the discard ability is offered");
    g.choose(activation);
    settle(&mut g);
    assert_eq!(g.s.object(goblin).zone(), Zone::Graveyard);
    while !g.s.stack().is_empty() {
        g.pass_both();
        settle(&mut g);
    }
    assert!(offered(&mut g, goblin));
}

/// See CR 514.3a: a trigger on the discard down to the maximum hand size gives the players
/// priority during the cleanup step, when the card may be cast.
#[test]
fn a_discard_at_cleanup_counts() {
    let mut g = game();
    g.give(g.me, ENGINE.name, Zone::Battlefield);
    let bolt = g.give(g.me, BOLT.name, Zone::Hand);
    for _ in 0..7 {
        g.give(g.me, LAND.name, Zone::Hand);
    }
    g.at(g.me, TurnStep::End);
    let turn = g.s.turn().number();
    while g.current().kind == DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.turn().step(), TurnStep::Cleanup);
    g.pick_object(bolt);
    settle(&mut g);
    assert_eq!(g.s.turn().number(), turn);
    assert_eq!(g.s.turn().step(), TurnStep::Cleanup);
    assert!(offered(&mut g, bolt));
}

#[test]
fn the_spell_goes_to_the_graveyard_and_is_not_cast_again() {
    let (mut g, bolt) = discarded(BOLT.name);
    let life = g.s.player(g.me).life();
    g.pick(for_mayhem(bolt));
    settle(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
    assert_eq!(g.s.object(bolt).zone(), Zone::Graveyard);
    // A second land could pay for it again.
    assert!(!offered(&mut g, bolt));
}

/// In a game whose players share a graveyard, "you discarded this card" is asked of the player
/// who would cast it.
#[test]
fn from_a_shared_graveyard_only_the_player_who_discarded_the_card_casts_it() {
    for mine in [true, false] {
        let t = GameTable::new(Format::SHARED_DECK, &CARDS, [DECK, &[]]).unwrap();
        let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
        begin(&t, &mut s);
        let me = s.turn().starting_player();
        let them = me.other();
        for player in [me, them] {
            for slot in super::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Hand))) {
                (s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Bottom)).unwrap();
            }
        }
        let find = |s: &State, name: &str| {
            *(s.library(me).iter())
                .find(|&&slot| s.definition_name(&t, slot) == name)
                .unwrap()
        };
        for player in [me, them] {
            let land = find(&s, LAND.name);
            s.claim(land, player);
            (s.move_object(&mut Sink::off(), land, Zone::Battlefield, Place::Top)).unwrap();
        }
        let discarder = if mine { me } else { them };
        let bolt = find(&s, BOLT.name);
        s.claim(bolt, discarder);
        (s.move_object(&mut Sink::off(), bolt, Zone::Hand, Place::Top)).unwrap();
        event::move_batch_by(
            &mut s,
            &t,
            &mut Sink::off(),
            discarder,
            Bitboard::single(bolt),
            Zone::Graveyard,
            Reason::Discard,
            event::Entry::default(),
        )
        .unwrap();
        assert!(!s.has_owner(bolt));
        let mut g = Game {
            t,
            s,
            x: Scratch::new(),
            me,
            them,
        };
        g.main(me);
        for player in [me, them] {
            g.s.board().set_priority(player);
            assert_eq!(offered(&mut g, bolt), player == discarder);
        }
    }
}

#[test]
fn a_game_with_no_mayhem_card_remembers_no_discard() {
    const PLAIN: &Decklist = &[(40, "Test Land"), (2, "Test Mayhem Outlet")];
    let mut g = Game::with(&CARDS, PLAIN, Profile::EXACT);
    assert!(!g.t.can(Capability::Mayhem));
    let land = g.give(g.me, LAND.name, Zone::Hand);
    let me = g.me;
    cast_free(&mut g, me, OUTLET.name);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
    assert_eq!(g.s.memos(land).iter().count(), 0);
}

/// The cast of `slot` with the mayhem an effect grants it.
const fn with_mayhem(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::GRANTED_MAYHEM,
    }
}

/// Whether the player with priority is offered `slot` with the mayhem an effect grants it.
fn granted(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), with_mayhem(slot)).is_some()
}

#[test]
fn a_granted_mayhem_cost_is_the_mana_cost() {
    let (mut g, gain) = discarded(GAIN.name);
    assert!(!granted(&mut g, gain));
    assert!(!castable_from_graveyard(&g.s, &g.t, g.me).contains(gain));
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert!(granted(&mut g, gain));
    assert!(castable_from_graveyard(&g.s, &g.t, g.me).contains(gain));
    assert!(!castable_from_graveyard(&g.s, &g.t, g.them).contains(gain));
    let life = g.s.player(g.me).life();
    g.pick(with_mayhem(gain));
    settle(&mut g);
    let (face, costs) = (&GAIN.faces[0], g.s.stack()[0].costs());
    let kinds = costs.kinds(face, g.t.keyed_grants());
    assert!(kinds.contains(CastingKind::Mayhem));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
    assert_eq!(g.s.object(gain).zone(), Zone::Graveyard);
    assert!(!granted(&mut g, gain));
}

/// Two copies of one card in the graveyard, of which only one was discarded this turn.
#[test]
fn granted_mayhem_reads_each_card_apart() {
    let (mut g, gain) = discarded(GAIN.name);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    let other = g.give(g.me, GAIN.name, Zone::Graveyard);
    assert!(granted(&mut g, gain));
    assert!(!granted(&mut g, other));
}

/// See CR 118.6: a card with no mana cost has a mayhem cost that can't be paid.
#[test]
fn a_card_with_no_mana_cost_is_not_cast_with_granted_mayhem() {
    let (mut g, costless) = discarded(COSTLESS.name);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert!(!granted(&mut g, costless));
    assert!(!castable_from_graveyard(&g.s, &g.t, g.me).contains(costless));
}

/// A card that prints mayhem {1} and costs {4}, with four lands: both ways are offered.
#[test]
fn a_card_with_both_mayhem_abilities_is_offered_both_costs() {
    let (mut g, bolt) = discarded(BOLT.name);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert!(offered(&mut g, bolt));
    assert!(!granted(&mut g, bolt));
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(offered(&mut g, bolt) && granted(&mut g, bolt));
}

/// "Spells you cast from your graveyard cost {2} less": {4} is paid with two lands from the
/// graveyard and not from the hand, both as the cast is offered and as it is paid for.
#[test]
fn only_a_spell_cast_from_the_graveyard_costs_less() {
    let (mut g, bolt) = discarded(BOLT.name);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    g.give(g.me, DISCOUNT.name, Zone::Battlefield);
    let held = g.give(g.me, BOLT.name, Zone::Hand);
    assert!(index_of(&g.current(), cast(held)).is_none());
    let life = g.s.player(g.me).life();
    g.pick(with_mayhem(bolt));
    settle(&mut g);
    assert_eq!(g.s.object(bolt).zone(), Zone::Stack);
    let untapped = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == LAND.name)
        .filter(|&&slot| g.s.derived(slot).controller == g.me && !g.s.object(slot).is_tapped())
        .count();
    assert_eq!(untapped, 0, "{{4}} less {{2}} takes both lands");
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
}

/// "The first spell you cast from your graveyard each turn costs {2} less": the spell cast from
/// the hand to discard the card is not the first of them.
#[test]
fn a_spell_cast_from_the_hand_is_not_the_first_from_the_graveyard() {
    let (mut g, bolt) = discarded(BOLT.name);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert!(!granted(&mut g, bolt), "{{4}} with two lands");
    g.give(g.me, FIRST_DISCOUNT.name, Zone::Battlefield);
    assert!(granted(&mut g, bolt));
    g.pick(with_mayhem(bolt));
    settle(&mut g);
    assert_eq!(g.s.object(bolt).zone(), Zone::Stack);
}

#[test]
fn a_discarded_land_with_mayhem_is_played_as_the_turns_land() {
    let (mut g, land) = discarded(PLAYED.name);
    let milled = g.give(g.me, PLAYED.name, Zone::Graveyard);
    assert!(index_of(&g.current(), Opt::PlayLand(milled)).is_none());
    let playable = castable_from_graveyard(&g.s, &g.t, g.me);
    assert!(playable.contains(land) && !playable.contains(milled));
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(g.me).lands_played(), 1);
    // The land play is used up.
    let held = g.give(g.me, PLAYED.name, Zone::Hand);
    assert!(index_of(&g.current(), Opt::PlayLand(held)).is_none());
}

#[test]
fn a_land_discarded_on_the_opponents_turn_is_not_played() {
    let mut g = game();
    let land = g.give(g.me, PLAYED.name, Zone::Hand);
    let (me, them) = (g.me, g.them);
    g.main(them);
    g.s.board().set_priority(me);
    cast_free(&mut g, me, OUTLET.name);
    g.s.board().set_priority(me);
    assert_eq!(g.s.discarded_this_turn_by(land), Some(me));
    assert!(index_of(&g.current(), Opt::PlayLand(land)).is_none());
}
