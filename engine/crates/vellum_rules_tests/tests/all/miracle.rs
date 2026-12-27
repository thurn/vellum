//! Miracle: a card revealed as it is drawn, the first its owner drew this turn, and cast for its
//! miracle cost as the linked trigger resolves, with test-only cards.

use vellum_card::prelude::{
    Ability, CardDef, Face, Types, deal_damage_to_any_target, draw, gain_life, land, nonland, you,
};
use vellum_card::{
    Amount, CastingOption, Castings, FaceIx, LayerSpec, ManaCost, Objects, Players, Replacement,
    RuleChange, SpellCost, Subject, TargetSpec, Trigger, TriggerEvent,
};

use super::LAND;
use super::cast::{Game, PONDER, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{ManaColor, Purpose};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::table::Capability;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile, miracle_payable,
};

/// A sorcery costing {4}{W}{W}: "You gain 5 life. Miracle {W}".
static MIRACLE: CardDef = CardDef {
    name: "Test Miracle",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost::new(4, [2, 0, 0, 0, 0, 0]),
        types: Types::SORCERY,
        casting: &[CastingOption::Miracle(ManaCost::new(0, [1, 0, 0, 0, 0, 0]))],
        abilities: &[
            Ability::spell().effect(&gain_life(you(), 5)),
            Ability::miracle(),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// An instant: "Draw a card."
static QUICK_DRAW: CardDef = CardDef {
    name: "Test Quick Draw",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&draw(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A sorcery: "Draw three cards."
static DRAW_THREE: CardDef = CardDef {
    name: "Test Draw Three",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&draw(you(), 3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Spells cost {1} more to cast."
static TAX_RULE: RuleChange =
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::More(1));
static TAX: CardDef = CardDef {
    name: "Test Tax",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&TAX_RULE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "This creature's power is equal to the number of cards in your hand."
static SCHOLAR: CardDef = CardDef {
    name: "Test Scholar",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(3),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[vellum_card::phrases::power_is(&Amount::Count(
                &vellum_card::effect::build::hand_of(&Players::You),
            ))],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A permanent with the storm god's compulsory first-draw-on-your-turn reveal branches.
static STORM_GOD: CardDef = CardDef {
    name: "Test Storm God",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::of(
                TriggerEvent::RevealFirstDrawOnYourTurn,
                Subject::A(land()),
            ))
            .effect(&draw(you(), 1)),
            Ability::triggered(&Trigger::of(
                TriggerEvent::RevealFirstDrawOnYourTurn,
                Subject::A(nonland()),
            ))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "If you would draw a card, you gain 1 life instead."
static DRAW_REPLACER: CardDef = CardDef {
    name: "Test Draw Replacer",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::replacing(&Replacement::draws(Players::You)).effect(&gain_life(you(), 1))
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &MIRACLE,
    &QUICK_DRAW,
    &DRAW_THREE,
    &PONDER,
    &TAX,
    &SCHOLAR,
    &STORM_GOD,
    &DRAW_REPLACER,
]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Miracle"),
    (2, "Test Quick Draw"),
    (2, "Test Draw Three"),
    (2, "Test Ponder"),
    (1, "Test Tax"),
    (2, "Test Scholar"),
    (2, "Test Storm God"),
    (1, "Test Draw Replacer"),
];

/// The cast of the card in `slot` for its miracle cost, its face's only casting option.
fn for_miracle(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// A game in which each player has `lands` untapped lands that tap for {W}.
fn setup(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    assert!(g.t.can(Capability::Miracle));
    for player in [g.me, g.them] {
        for _ in 0..lands {
            g.give(player, LAND.name, Zone::Battlefield);
        }
    }
    g
}

/// Passes priority until a player is asked whether to reveal a card for miracle.
fn to_miracle_question(g: &mut Game) -> Decision {
    for _ in 0..40 {
        let d = g.decide();
        if d.prompt.purpose == Purpose::Miracle {
            return d;
        }
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        g.choose(Choice(0));
    }
    panic!("no miracle question");
}

/// Casts the card in `slot` from `player`'s hand, its cost already payable, and both players
/// pass once so that it resolves.
fn cast_and_pass(g: &mut Game, slot: Slot) {
    g.pick(cast(slot));
    g.pass_both();
}

/// Lets the miracle trigger resolve and casts `card` for its miracle cost from the offer.
fn cast_from_trigger(g: &mut Game, card: Slot) {
    // The trigger goes on the stack as the next decision is asked.
    g.current();
    assert_eq!(g.s.stack().len(), 1, "the miracle trigger waits alone");
    g.pass_both();
    let offer = g.current();
    assert_eq!(offer.kind, DecisionKind::CastOffer);
    assert_eq!(offer.prompt.purpose, Purpose::CastOffer);
    assert!(
        index_of(&offer, cast(card)).is_none(),
        "the mana cost is never offered"
    );
    g.pick(for_miracle(card));
    let spell = g.s.stack().last().expect("the spell cast");
    assert_eq!(spell.costs(), Castings::only(0));
    assert_eq!(g.s.object(card).zone(), Zone::Stack);
}

#[test]
fn a_card_drawn_first_in_its_owners_draw_step_is_revealed_and_cast_for_its_miracle_cost() {
    let mut g = setup(1);
    let (me, them) = (g.me, g.them);
    let card = g.on_top(them, MIRACLE.name);

    let question = to_miracle_question(&mut g);
    assert_eq!(question.player, them);
    assert_eq!(question.kind, DecisionKind::YesNo);
    assert_eq!(question.about, Bitboard::single(card));
    assert_eq!(g.s.turn().active(), them);
    assert!(!g.s.knows(me, card), "the other seat has not seen the card");

    g.pick(Opt::Yes);
    assert_eq!(g.s.turn().step(), TurnStep::Draw);
    assert!(g.s.zone(ZoneKey::Of(them, Zone::Hand)).contains(card));
    assert!(
        g.s.knows(me, card),
        "the card is revealed to the other seat"
    );

    // A sorcery is cast for {W} as the trigger resolves, in the draw step.
    cast_from_trigger(&mut g, card);
    assert_eq!(g.s.turn().step(), TurnStep::Draw);
    g.pass_both();
    assert_eq!(g.s.player(them).life(), 25);
    assert_eq!(g.s.object(card).zone(), Zone::Graveyard);
}

#[test]
fn a_card_drawn_first_on_the_opponents_turn_is_cast_for_its_miracle_cost() {
    let mut g = setup(1);
    let (me, them) = (g.me, g.them);
    let quick = g.give(me, QUICK_DRAW.name, Zone::Hand);
    let card = g.on_top(me, MIRACLE.name);
    g.main(them);
    // They pass, and the instant draws my first card this turn.
    g.choose(Choice(0));
    cast_and_pass(&mut g, quick);

    let question = g.decide();
    assert_eq!(question.prompt.purpose, Purpose::Miracle);
    assert_eq!(question.player, me);
    g.pick(Opt::Yes);
    assert!(g.s.knows(them, card));
    cast_from_trigger(&mut g, card);
    assert_eq!(g.s.turn().active(), them);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 25);
}

#[test]
fn a_card_drawn_second_or_put_into_the_hand_is_not_asked_about() {
    let mut g = setup(1);
    let (me, them) = (g.me, g.them);
    let first = g.give(me, QUICK_DRAW.name, Zone::Hand);

    // Put into the hand by an effect: no draw, so nothing is asked.
    let put = g.give(me, MIRACLE.name, Zone::Library);
    let into_hand = event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(put),
        Zone::Hand,
        Reason::Effect,
        Entry::default(),
    );
    into_hand.unwrap();
    assert_eq!(g.current().kind, DecisionKind::Priority);

    // The first card drawn is a land, and the second, the card with miracle, is not asked
    // about.
    g.on_top(me, LAND.name);
    cast_and_pass(&mut g, first);
    let card = g.on_top(me, MIRACLE.name);
    let second = g.give(me, QUICK_DRAW.name, Zone::Hand);
    cast_and_pass(&mut g, second);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    assert!(g.s.zone(ZoneKey::Of(me, Zone::Hand)).contains(card));
    assert!(g.s.stack().is_empty() && g.s.triggers().is_empty());
    assert!(!g.s.knows(them, card));
}

#[test]
fn a_card_not_revealed_stays_hidden_and_does_not_trigger() {
    let mut g = setup(1);
    let (me, them) = (g.me, g.them);
    let card = g.on_top(them, MIRACLE.name);
    to_miracle_question(&mut g);
    g.pick(Opt::No);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority);
    assert!(g.s.stack().is_empty() && g.s.triggers().is_empty());
    assert!(!g.s.knows(me, card));
}

#[test]
fn a_draw_of_three_asks_before_the_second_card_and_triggers_after_it_finishes() {
    let mut g = setup(1);
    let me = g.me;
    let spell = g.give(me, DRAW_THREE.name, Zone::Hand);
    let third = g.on_top(me, LAND.name);
    let second = g.on_top(me, LAND.name);
    let card = g.on_top(me, MIRACLE.name);
    cast_and_pass(&mut g, spell);

    let question = g.decide();
    assert_eq!(question.prompt.purpose, Purpose::Miracle);
    // The question comes as the first card is drawn, with the other two still in the library.
    let shown = crate::facade::view(&g.s, &g.t, &mut g.x);
    let hand = shown.zone(ZoneKey::Of(me, Zone::Hand));
    assert!(hand.contains(card));
    assert!(!hand.contains(second) && !hand.contains(third));

    g.pick(Opt::Yes);
    let hand = g.s.zone(ZoneKey::Of(me, Zone::Hand));
    assert!(hand.contains(card) && hand.contains(second) && hand.contains(third));
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    cast_from_trigger(&mut g, card);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 25);
}

/// The question comes as the draw step's draw happens. The position shown while it is open
/// counts the card drawn in the power of a creature that counts the hand.
#[test]
fn the_position_shown_at_the_question_counts_the_card_drawn() {
    let mut g = setup(1);
    let them = g.them;
    let scholar = g.give(them, SCHOLAR.name, Zone::Battlefield);
    g.on_top(them, MIRACLE.name);
    to_miracle_question(&mut g);
    let shown = crate::facade::view(&g.s, &g.t, &mut g.x);
    let hand = shown.zone(ZoneKey::Of(them, Zone::Hand)).count();
    assert_eq!(i64::from(shown.derived(scholar).power), i64::from(hand));
}

/// An agent asks of that position whether the card could be cast for its miracle cost, which
/// reads the rule changes in force. The scholar is what the draw makes out of date.
#[test]
fn the_position_shown_at_the_question_answers_whether_the_miracle_cost_is_payable() {
    for (lands, payable) in [(1, false), (2, true)] {
        let mut g = setup(lands);
        let them = g.them;
        g.give(them, SCHOLAR.name, Zone::Battlefield);
        g.give(them, TAX.name, Zone::Battlefield);
        let card = g.on_top(them, MIRACLE.name);
        to_miracle_question(&mut g);
        let shown = crate::facade::view(&g.s, &g.t, &mut g.x);
        assert_eq!(miracle_payable(shown, &g.t, them, card), payable);
    }
}

#[test]
fn a_card_the_drawing_effect_puts_back_is_not_cast() {
    let mut g = setup(1);
    let me = g.me;
    let ponder = g.give(me, PONDER.name, Zone::Hand);
    let added = g.s.add_mana(me, None, ManaColor::Blue, 1).unwrap();
    g.x.events.push(added);
    g.on_top(me, LAND.name);
    let card = g.on_top(me, MIRACLE.name);
    cast_and_pass(&mut g, ponder);
    assert_eq!(g.decide().prompt.purpose, Purpose::Miracle);
    g.pick(Opt::Yes);
    // Ponder puts the card back on top of the library.
    g.pick_object(card);
    assert_eq!(g.s.library(me).last(), Some(&card));

    // The trigger resolves with nothing to cast.
    g.current();
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(card).zone(), Zone::Library);
}

#[test]
fn a_revealed_card_that_leaves_the_hand_before_the_trigger_resolves_is_not_cast() {
    let mut g = setup(1);
    let them = g.them;
    let card = g.on_top(them, MIRACLE.name);
    to_miracle_question(&mut g);
    g.pick(Opt::Yes);
    g.current();
    assert_eq!(g.s.stack().len(), 1);
    let discarded = event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(card),
        Zone::Graveyard,
        Reason::Discard,
        Entry::default(),
    );
    discarded.unwrap();
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(card).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(them).life(), 20);
}

#[test]
fn a_cost_increase_applies_to_the_miracle_cost() {
    // {W} and {1} more cannot be paid with one land, which the rollout policy reads too.
    let mut g = setup(1);
    let them = g.them;
    g.give(them, TAX.name, Zone::Battlefield);
    let card = g.on_top(them, MIRACLE.name);
    to_miracle_question(&mut g);
    g.current();
    assert!(!miracle_payable(&g.s, &g.t, them, card));

    // With two lands it is cast, and both pay.
    let mut g = setup(2);
    g.give(them, TAX.name, Zone::Battlefield);
    let card = g.on_top(them, MIRACLE.name);
    to_miracle_question(&mut g);
    g.current();
    assert!(miracle_payable(&g.s, &g.t, them, card));
    g.pick(Opt::Yes);
    cast_from_trigger(&mut g, card);
    let lands: Vec<Slot> = (g.s.battlefield().iter().copied())
        .filter(|&slot| {
            g.s.controller(slot) == them && g.s.definition_name(&g.t, slot) == LAND.name
        })
        .collect();
    assert_eq!(lands.len(), 2);
    assert!(
        lands.iter().all(|&slot| g.s.object(slot).is_tapped()),
        "both lands paid {{W}} and {{1}}"
    );
}

fn reveal_events_for(g: &Game, slot: Slot) -> usize {
    g.x.events
        .events()
        .iter()
        .filter(|e| {
            matches!(
                e,
                event::Event::Reveal { slot: revealed, .. } if *revealed == slot
            )
        })
        .count()
}

#[test]
fn compulsory_first_draw_reveals_once_and_branches_on_land_or_nonland() {
    // Land branch: reveals once publicly, queues only the land draw trigger, no recursion.
    let mut g = setup(0);
    g.x = crate::facade::Scratch::recording();
    let me = g.me;
    let them = g.them;
    g.give(me, STORM_GOD.name, Zone::Battlefield);
    let _bonus_draw = g.on_top(me, TAX.name);
    let top_land = g.on_top(me, LAND.name);
    let spell = g.give(me, QUICK_DRAW.name, Zone::Hand);
    let hand_before = g.s.zone(ZoneKey::Of(me, Zone::Hand)).count();
    let reveals_before = reveal_events_for(&g, top_land);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(
        reveal_events_for(&g, top_land) - reveals_before,
        1,
        "revealed once for both branches"
    );
    assert!(
        g.s.knows(them, top_land),
        "opponent knows the revealed card"
    );
    assert_eq!(g.s.stack().len(), 1, "only the land branch triggered");
    g.pass_both();
    assert!(g.s.stack().is_empty(), "bonus draw did not recurse");
    assert_eq!(
        g.s.zone(ZoneKey::Of(me, Zone::Hand)).count(),
        hand_before + 1,
        "cast -1, drew +2"
    );

    // Nonland branch: reveals once publicly, asks for any target, deals 3 damage.
    let mut g = setup(0);
    g.x = crate::facade::Scratch::recording();
    let me = g.me;
    let them = g.them;
    g.give(me, STORM_GOD.name, Zone::Battlefield);
    let nonland_card = g.on_top(me, TAX.name);
    let spell = g.give(me, QUICK_DRAW.name, Zone::Hand);
    let reveals_before = reveal_events_for(&g, nonland_card);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(reveal_events_for(&g, nonland_card) - reveals_before, 1);
    assert!(g.s.knows(them, nonland_card));
    let d = g.current();
    assert_eq!(
        d.kind,
        DecisionKind::Target,
        "nonland branch asks for target"
    );
    g.pick(Opt::Player(them));
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.player(them).life(), 17);
}

#[test]
fn two_copies_of_compulsory_first_draw_both_trigger() {
    let mut g = setup(0);
    let me = g.me;
    let them = g.them;
    g.give(me, STORM_GOD.name, Zone::Battlefield);
    g.give(me, STORM_GOD.name, Zone::Battlefield);
    let nonland_card = g.on_top(me, TAX.name);
    let spell = g.give(me, QUICK_DRAW.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    assert!(g.s.knows(them, nonland_card));
    // Two triggers wait to be stacked: choose order, then target `them` for both.
    for _ in 0..2 {
        let d = g.current();
        if d.kind == DecisionKind::TriggerOrder {
            g.choose(Choice(0));
        }
        assert_eq!(g.current().kind, DecisionKind::Target);
        g.pick(Opt::Player(them));
    }
    assert_eq!(g.s.stack().len(), 2);
    g.pass_both();
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.player(them).life(), 14, "two copies dealt 6 total");
}

#[test]
fn compulsory_first_draw_before_draw_step_uses_up_the_turn_and_skips_other_turns() {
    // Draw on opponent's turn: does not reveal or trigger.
    let mut g = setup(0);
    let me = g.me;
    let them = g.them;
    g.give(them, STORM_GOD.name, Zone::Battlefield);
    let their_top = g.on_top(them, TAX.name);
    let their_spell = g.give(them, QUICK_DRAW.name, Zone::Hand);
    g.pick(Opt::Pass);
    g.pick(cast(their_spell));
    g.pass_both();
    assert!(g.s.stack().is_empty(), "no trigger on opponent's turn");
    assert!(!g.s.knows(me, their_top), "not revealed on opponent's turn");

    // Give `them` an instant so the engine stops in `them`'s upkeep, then draw before draw step.
    let upkeep_spell = g.give(them, QUICK_DRAW.name, Zone::Hand);
    let draw_step_card = g.on_top(them, SCHOLAR.name);
    let upkeep_draw = g.on_top(them, DRAW_THREE.name);
    while {
        g.decide();
        !(g.s.turn().active() == them && g.s.turn().step() == TurnStep::Upkeep)
    } {
        g.pick(Opt::Pass);
    }
    g.pick(cast(upkeep_spell));
    g.pass_both();
    assert!(g.s.knows(me, upkeep_draw), "revealed on upkeep draw");
    assert_eq!(g.current().kind, DecisionKind::Target);
    g.pick(Opt::Player(me));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 17);

    // The draw step draw is now the second draw of `them`'s turn: no reveal or trigger.
    while {
        g.decide();
        !(g.s.turn().active() == them && g.s.turn().step() == TurnStep::PrecombatMain)
    } {
        g.pick(Opt::Pass);
    }
    assert!(g.s.stack().is_empty());
    assert!(!g.s.knows(me, draw_step_card));
    assert_eq!(g.s.player(me).life(), 17);
}

#[test]
fn replaced_first_draw_does_not_count_and_control_change_uses_actual_controller() {
    // Replacement of the first draw: replaced draw does not trigger; next actual draw does.
    let mut g = setup(0);
    let me = g.me;
    let them = g.them;
    g.give(me, STORM_GOD.name, Zone::Battlefield);
    let replacer = g.give(me, DRAW_REPLACER.name, Zone::Battlefield);
    let top = g.on_top(me, TAX.name);
    let first_spell = g.give(me, QUICK_DRAW.name, Zone::Hand);
    g.pick(cast(first_spell));
    g.pass_both();
    assert!(g.s.stack().is_empty(), "replaced draw did not trigger");
    assert!(!g.s.knows(them, top), "replaced draw did not reveal");
    assert_eq!(g.s.player(me).life(), 21);

    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        replacer,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    let second_spell = g.give(me, QUICK_DRAW.name, Zone::Hand);
    g.pick(cast(second_spell));
    g.pass_both();
    assert!(g.s.knows(them, top), "next actual draw revealed");
    assert_eq!(g.current().kind, DecisionKind::Target);
    g.pick(Opt::Player(them));
    g.pass_both();
    assert_eq!(g.s.player(them).life(), 17);

    // Change of control: new controller reveals on their turn, old controller does not.
    let mut g = setup(0);
    let me = g.me;
    let them = g.them;
    let god = g.give(me, STORM_GOD.name, Zone::Battlefield);
    g.s.board().set_controller(god, them);
    let my_top = g.on_top(me, TAX.name);
    let my_spell = g.give(me, QUICK_DRAW.name, Zone::Hand);
    g.pick(cast(my_spell));
    g.pass_both();
    assert!(g.s.stack().is_empty(), "old controller does not trigger");
    assert!(!g.s.knows(them, my_top));

    let their_top = g.on_top(them, TAX.name);
    // Pass to `them`'s turn: their draw-step draw triggers for `them` (the new controller).
    while g.decide().kind != DecisionKind::Target {
        g.pick(Opt::Pass);
    }
    let d = g.current();
    assert!(
        g.s.knows(me, their_top),
        "new controller's first draw revealed"
    );
    assert_eq!(d.player, them, "trigger is controlled by new controller");
    g.pick(Opt::Player(me));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 17);
}
