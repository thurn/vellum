//! Cards an effect has become foretold, the first card a player foretells in a turn (CR 702.143),
//! what counts as exiled by a spell or ability, and permanents that a replacement effect exiles until
//! the next end step (CR 614.1a, 603.7a). Tested with test-only cards.

use vellum_card::definition::card;
use vellum_card::effect::build::{
    become_foretold_for_less, cards_in, carried_object, choose, create_tokens, creature, destroy,
    exile, gain_life, permanents, replace_until, return_to_battlefield, sequence, this, those, you,
};
use vellum_card::{
    Ability, AbilityCost, Amount, CardDef, CastingOption, Castings, Cost, CostAction, CostPart,
    CounterKind, Duration, Effect, Face, FaceDownEffect, Filter, KeywordEffect, PermitStatus,
    Place, Players, Prompt, Purpose, Replacement, RuleChange, Trigger, Types, mana,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::decision::{Choice, DecisionKind, Opt};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decklist, Profile};

const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const ENCHANTMENT: Face = Face {
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const CREATURE: Face = Face {
    types: Types::CREATURE,
    has_mana_cost: true,
    power: Some(1),
    toughness: Some(1),
    ..Face::EMPTY
};
static GAIN_ONE: Effect = gain_life(Players::You, 1);

/// {4}, "You gain 1 life. Foretell {W}".
static PRINTED: CardDef = card(
    "Effects Printed",
    &[Face {
        cost: mana("{4}"),
        abilities: &[Ability::spell().effect(&GAIN_ONE), Ability::foretell()],
        casting: &[CastingOption::Foretell(mana("{W}"))],
        ..INSTANT
    }],
);
/// {0}, "Exile a card from your hand face down. It becomes foretold. Its foretell cost is its mana
/// cost reduced by {2}."
static SEER: CardDef = card(
    "Effects Seer",
    &[Face {
        abilities: &[Ability::spell().effect(&sequence(&[
            choose(
                you(),
                cards_in(vellum_card::Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                those(),
            ))),
            become_foretold_for_less(you(), those()),
        ]))],
        ..INSTANT
    }],
);
/// "Whenever you foretell a card, you gain 1 life."
static WATCHER: CardDef = card(
    "Effects Watcher",
    &[Face {
        abilities: &[Ability::triggered(&Trigger::foretells(Players::You)).effect(&GAIN_ONE)],
        ..ENCHANTMENT
    }],
);
static FIRST_FREE: RuleChange =
    RuleChange::ability_costs(Players::You, AbilityCost::FIRST_FORETELL_FREE);
/// "The first card you foretell each turn costs {0} to foretell."
static FREE: CardDef = card(
    "Effects Free",
    &[Face {
        abilities: &[Ability::rule_change(&FIRST_FREE)],
        ..ENCHANTMENT
    }],
);
/// "Whenever one or more cards are put into exile from your hand or a spell or ability you control
/// exiles one or more permanents from the battlefield, put that many +1/+1 counters on this."
static COUNTER: CardDef = card(
    "Effects Counter",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::exiled_from_hand_or_by_you()).effect(
                &Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Carried,
                },
            ),
        ],
        ..ENCHANTMENT
    }],
);
static SOLDIER: CardDef = card("Effects Soldier", &[CREATURE]);
static BODY: CardDef = card("Effects Body", &[CREATURE]);
/// {0}, "Create three 1/1 creature tokens."
static MUSTER: CardDef = card(
    "Effects Muster",
    &[Face {
        abilities: &[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 3))],
        ..INSTANT
    }],
)
.creating(&[&SOLDIER]);
/// {0}, "Exile all creatures."
static BANISH: CardDef = card(
    "Effects Banish",
    &[Face {
        abilities: &[Ability::spell().effect(&exile(permanents(creature())))],
        ..INSTANT
    }],
);
/// {0}, "Destroy all creatures."
static SLAY: CardDef = card(
    "Effects Slay",
    &[Face {
        abilities: &[Ability::spell().effect(&destroy(permanents(creature())))],
        ..INSTANT
    }],
);
/// "Exile this creature: You gain 1 life."
static MARTYR: CardDef = card(
    "Effects Martyr",
    &[Face {
        abilities: &[
            Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Exile)]))
                .effect(&GAIN_ONE),
        ],
        ..CREATURE
    }],
);
/// "If a permanent would be put into a graveyard from anywhere, exile it instead."
static PEACE: CardDef = card(
    "Effects Peace",
    &[Face {
        abilities: &[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            vellum_card::Zone::Graveyard,
            vellum_card::Zone::Exile,
        ))],
        ..ENCHANTMENT
    }],
);
static RETURNED_LATER: Replacement =
    Replacement::exiles_dying_until_end_step(&Filter::Whose(&Players::You), 1);
/// {0}, "If a permanent you control would be put into a graveyard from the battlefield this turn,
/// exile it instead. Return it to the battlefield under its owner's control at the beginning of the
/// next end step."
static RESCUE: CardDef = card(
    "Effects Rescue",
    &[Face {
        abilities: &[
            Ability::spell().effect(&replace_until(&RETURNED_LATER, Duration::EndOfTurn)),
            Ability::triggered(
                &Trigger::step(vellum_card::TurnStep::End, Players::EachPlayer).next(),
            )
            .effect(&return_to_battlefield(carried_object())),
        ],
        ..INSTANT
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &PRINTED, &SEER, &WATCHER, &FREE, &COUNTER, &BODY, &MUSTER, &BANISH, &SLAY, &MARTYR,
    &RESCUE, &PEACE,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (4, PRINTED.name),
    (4, SEER.name),
    (2, WATCHER.name),
    (2, FREE.name),
    (4, COUNTER.name),
    (4, BODY.name),
    (4, MUSTER.name),
    (4, BANISH.name),
    (4, SLAY.name),
    (2, MARTYR.name),
    (4, RESCUE.name),
    (4, PEACE.name),
];

/// A game whose starting player has `permanents` and `lands` lands, in their main phase.
fn with(permanents: &[&str], lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in permanents {
        g.give(g.me, name, Zone::Battlefield);
    }
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

/// The starting player casts a card named `name` from their hand, and both players let it resolve.
fn resolve(g: &mut Game, name: &str) {
    let me = g.me;
    resolve_for(g, me, name);
}

/// [`resolve`] of a card that `player` casts.
fn resolve_for(g: &mut Game, player: Seat, name: &str) {
    let slot = g.give(player, name, Zone::Hand);
    g.s.board().set_priority(player);
    g.pick(cast(slot));
    g.pass_both();
}

/// Lets everything on the stack resolve.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&s| g.s.object(s).is_tapped())
        .count()
}

fn counters(g: &Game, slot: Slot) -> i64 {
    vellum_kernel::Number::to_i64(g.s.counters_of(slot, CounterKind::PlusOne))
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

fn foretell(g: &mut Game, slot: Slot) {
    let d = g.current();
    let action = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .find(|o| matches!(o, Opt::Activate { slot: s, .. } if *s == slot))
        .expect("foretelling is offered");
    g.pick(action);
    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
}

/// The casts of the card in `slot` that are offered now.
fn casts_of(g: &mut Game, slot: Slot) -> Vec<Castings> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast { slot: s, how }) if s == slot => Some(how.costs()),
            _ => None,
        })
        .collect()
}

/// Plays on, passing, until `done`.
fn pass_until(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..80 {
        if done(g) {
            return;
        }
        // `decide` would pass on past an end step where nobody can act, but begins the next turn.
        let d = if g.s.turn().step() == TurnStep::Cleanup {
            g.decide()
        } else {
            g.current()
        };
        g.choose(index_of(&d, Opt::Pass).unwrap_or(Choice(0)));
    }
    panic!("never reached");
}

#[test]
fn a_card_with_foretell_that_an_effect_foretells_has_two_foretell_costs() {
    let mut g = with(&[WATCHER.name], 4);
    let printed = g.give(g.me, PRINTED.name, Zone::Hand);
    resolve(&mut g, SEER.name);
    assert_eq!(g.s.object(printed).zone(), Zone::Exile);
    assert!(g.s.object(printed).face().is_face_down());
    assert!(
        g.s.stack().is_empty() && life(&g) == 20,
        "its owner did not foretell it"
    );
    let status = (g.s.cast_permissions())
        .find(|p| p.card.slot == printed)
        .map(|p| p.terms.status);
    assert_eq!(status, Some(PermitStatus::ForetoldForLess));
    assert!(casts_of(&mut g, printed).is_empty(), "not in the same turn");
    let turn = g.s.turn().number();
    pass_until(&mut g, |g| g.s.turn().number() != turn);
    g.main(g.them);
    let me = g.me;
    let lands = |g: &mut Game, untapped: usize| {
        let mut mine = g.s.battlefield().to_vec();
        mine.retain(|&s| g.s.definition_name(&g.t, s) == LAND.name && g.s.controller(s) == me);
        for (i, slot) in mine.into_iter().enumerate() {
            g.s.board().set_tapped(slot, i >= untapped);
        }
        g.s.board().set_priority(me);
    };
    lands(&mut g, 0);
    assert!(casts_of(&mut g, printed).is_empty());
    lands(&mut g, 1);
    assert_eq!(casts_of(&mut g, printed).len(), 1, "its own {{W}}");
    lands(&mut g, 2);
    let both = casts_of(&mut g, printed);
    assert_eq!(both.len(), 2, "and {{4}} reduced by {{2}}: {both:?}");
}

#[test]
fn a_land_an_effect_foretells_can_never_be_played() {
    let mut g = with(&[], 3);
    let land = g.give(g.me, LAND.name, Zone::Hand);
    resolve(&mut g, SEER.name);
    assert_eq!(g.s.object(land).zone(), Zone::Exile);
    for turn in 2..4 {
        pass_until(&mut g, |g| g.s.turn().number() == turn);
        let active = g.s.turn().active();
        g.main(active);
        g.s.board().set_priority(g.me);
        assert!(casts_of(&mut g, land).is_empty());
        let d = g.current();
        assert!(!(0..d.len()).any(|i| matches!(
            d.candidates.option(Choice::at(i)),
            Some(Opt::PlayLand(slot, ..)) if slot == land
        )));
    }
}

#[test]
fn a_foretell_before_the_rule_arrived_is_the_first_and_an_effects_is_none() {
    let mut g = with(&[FREE.name], 6);
    // An effect foretells one: the player's own is still the first.
    g.give(g.me, PRINTED.name, Zone::Hand);
    resolve(&mut g, SEER.name);
    let (first, second) = (
        g.give(g.me, PRINTED.name, Zone::Hand),
        g.give(g.me, PRINTED.name, Zone::Hand),
    );
    foretell(&mut g, first);
    assert_eq!(tapped(&g), 0);
    foretell(&mut g, second);
    assert_eq!(tapped(&g), 2);

    let mut g = with(&[], 6);
    let (first, second) = (
        g.give(g.me, PRINTED.name, Zone::Hand),
        g.give(g.me, PRINTED.name, Zone::Hand),
    );
    foretell(&mut g, first);
    assert_eq!(tapped(&g), 2);
    g.give(g.me, FREE.name, Zone::Battlefield);
    foretell(&mut g, second);
    assert_eq!(tapped(&g), 4, "the first was before the rule");
}

#[test]
fn one_trigger_counts_every_permanent_a_spell_exiles_and_none_that_a_cost_does() {
    let mut g = with(&[BODY.name, MARTYR.name], 0);
    let mine = g.give(g.me, COUNTER.name, Zone::Battlefield);
    let theirs = g.give(g.them, COUNTER.name, Zone::Battlefield);
    let martyr = (g.s.battlefield().iter().copied())
        .find(|&s| g.s.definition_name(&g.t, s) == MARTYR.name)
        .expect("the martyr");
    g.give(g.them, BODY.name, Zone::Battlefield);
    resolve(&mut g, MUSTER.name);
    let d = g.current();
    let action = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .find(|o| matches!(o, Opt::Activate { slot, .. } if *slot == martyr))
        .expect("the martyr's ability");
    g.pick(action);
    settle(&mut g);
    assert_eq!(g.s.object(martyr).zone(), Zone::Exile);
    assert_eq!(counters(&g, mine), 0, "a cost is no exile by the ability");
    resolve(&mut g, BANISH.name);
    assert_eq!(
        g.s.stack().len(),
        1,
        "one trigger, and none of the opponent's"
    );
    settle(&mut g);
    assert_eq!(counters(&g, mine), 5, "two creatures and three tokens");
    assert_eq!(counters(&g, theirs), 0);
}

/// The permanent's replacement effect exiles the creatures, not the spell that would destroy them.
#[test]
fn whoever_controls_the_replacement_effect_that_exiles_is_the_one_who_does() {
    for mine in [true, false] {
        let mut g = with(&[BODY.name], 0);
        let counter = g.give(g.me, COUNTER.name, Zone::Battlefield);
        let (peace, slays) = if mine { (g.me, g.them) } else { (g.them, g.me) };
        g.give(peace, PEACE.name, Zone::Battlefield);
        resolve_for(&mut g, slays, SLAY.name);
        settle(&mut g);
        assert_eq!(counters(&g, counter), i64::from(mine));
    }
}

#[test]
fn permanents_exiled_until_the_end_step_return_apart_and_tokens_do_not() {
    let mut g = with(&[BODY.name], 0);
    let counter = g.give(g.me, COUNTER.name, Zone::Battlefield);
    // Two copies of one spell are one result, so nothing is asked.
    resolve(&mut g, RESCUE.name);
    resolve(&mut g, RESCUE.name);
    // One that arrives after the spell resolved is covered too.
    let later = g.give(g.me, BODY.name, Zone::Battlefield);
    let theirs = g.give(g.them, BODY.name, Zone::Battlefield);
    resolve(&mut g, MUSTER.name);
    let them = g.them;
    resolve_for(&mut g, them, SLAY.name);
    assert_eq!(g.s.object(later).zone(), Zone::Exile);
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
    assert_eq!(g.s.stack().len(), 1, "the effect's controller exiled them");
    settle(&mut g);
    assert_eq!(counters(&g, counter), 5);
    pass_until(&mut g, |g| {
        g.s.turn().step() == TurnStep::End && !g.s.stack().is_empty()
    });
    assert_eq!(g.s.stack().len(), 2, "one for each card");
    settle(&mut g);
    let bodies = (g.s.battlefield().iter())
        .filter(|&&s| g.s.controller(s) == g.me && g.s.definition_name(&g.t, s) == BODY.name)
        .count();
    assert_eq!(bodies, 2);
    let tokens = (g.s.battlefield().iter()).any(|&s| g.s.object(s).is_token());
    assert!(!tokens);
}

#[test]
fn a_permanent_exiled_as_an_end_step_goes_on_waits_for_the_next_one() {
    let mut g = with(&[], 0);
    let body = g.give(g.me, BODY.name, Zone::Battlefield);
    g.at(g.me, TurnStep::End);
    resolve(&mut g, RESCUE.name);
    resolve(&mut g, SLAY.name);
    assert_eq!(g.s.object(body).zone(), Zone::Exile);
    let turn = g.s.turn().number();
    pass_until(&mut g, |g| g.s.turn().number() != turn);
    assert_eq!(g.s.object(body).zone(), Zone::Exile);
    pass_until(&mut g, |g| {
        g.s.turn().step() == TurnStep::End && !g.s.stack().is_empty()
    });
    settle(&mut g);
    assert_eq!(g.s.object(body).zone(), Zone::Battlefield);
    assert_eq!(g.current().kind, DecisionKind::Priority);
}
