//! Champion, with test-only cards: what may be exiled, who chooses and when, what is sacrificed,
//! and which card the second ability returns.
//!
//! Implements: none. Exercises CR 702.72 (champion).

use vellum_card::SubtypeWords;
use vellum_card::prelude::*;

use super::LAND;
use super::batched_triggers::{create_tokens_via_rules, large_game_of};
use super::cast::{Game, cast};
use super::events::with_game;
use super::stacks::refresh_and_decide;
use crate::facade::card::Purpose;
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{Duration, StackEntry};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile, Replay, Scratch, apply,
};

const GOBLIN_OR_SHAMAN: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Goblin),
    Filter::Subtype(Subtype::Shaman),
]);
const CHAMPION: Ability = Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
    filter: &GOBLIN_OR_SHAMAN,
}));

const fn creature(subtypes: Subtypes, keywords: Keywords, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(subtypes),
        keywords,
        power: Some(2),
        toughness: Some(2),
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const GOBLIN: Subtypes = Subtypes::of(&[Subtype::Goblin]);

/// A Goblin with "Champion a Goblin or Shaman", the shape of Lightning Crafter.
static CHAMPIONING: CardDef = card(
    "Test Champion",
    &[creature(
        GOBLIN,
        Keywords::NONE,
        &[CHAMPION, Ability::champion_return()],
    )],
);
/// "When this creature enters, you gain 1 life."
static GREETER: CardDef = card(
    "Test Greeter",
    &[creature(
        GOBLIN,
        Keywords::NONE,
        &[Ability::triggered(&Trigger::ENTERS).effect(&gain_life(you(), 1))],
    )],
);
/// A Goblin that nothing can target.
static SHROUDED: CardDef = card("Test Shrouded", &[creature(GOBLIN, Keywords::SHROUD, &[])]);
static CHANGELING: CardDef = card(
    "Test Changeling",
    &[creature(
        Subtypes::every(Types::CREATURE),
        Keywords::CHANGELING,
        &[],
    )],
);
/// A Goblin that is no creature.
static BANNER: CardDef = card(
    "Test Banner",
    &[Face {
        types: Types::ENCHANTMENT.union(Types::KINDRED),
        subtypes: SubtypeWords::new(GOBLIN),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// Neither a Goblin nor a Shaman.
static BEAR: CardDef = card(
    "Test Bear",
    &[creature(
        Subtypes::of(&[Subtype::Bear]),
        Keywords::NONE,
        &[],
    )],
);
static GOBLIN_TOKEN: CardDef = card(
    "Test Goblin Token",
    &[creature(GOBLIN, Keywords::NONE, &[])],
);
/// "Create a Goblin token."
static MUSTER: CardDef = CardDef {
    tokens: &[&GOBLIN_TOKEN],
    ..card(
        "Test Muster",
        &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().effect(&create_tokens(you(), &GOBLIN_TOKEN, 1))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    )
};
/// "Create a token that's a copy of target creature."
static MIRROR: CardDef = card(
    "Test Mirror",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&create_copy(you(), target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &CHAMPIONING,
    &GREETER,
    &SHROUDED,
    &CHANGELING,
    &BANNER,
    &BEAR,
    &MUSTER,
    &MIRROR,
]);

const DECK: &Decklist = &[
    (30, LAND.name),
    (3, CHAMPIONING.name),
    (2, GREETER.name),
    (1, SHROUDED.name),
    (1, CHANGELING.name),
    (1, BANNER.name),
    (2, BEAR.name),
    (1, MUSTER.name),
    (1, MIRROR.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn mine(g: &mut Game, name: &str) -> Slot {
    g.give(g.me, name, Zone::Battlefield)
}

/// Casts the card named `name` from the starting player's hand and lets the spell resolve,
/// leaving its triggers on the stack. Returns the card.
fn enter(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    slot
}

/// Passes until champion asks whether to exile a permanent, and returns the question, or until
/// the stack is empty, `None`.
fn question(g: &mut Game) -> Option<Decision> {
    loop {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            return None;
        }
        let d = g.current();
        match d.kind {
            DecisionKind::YesNo if d.prompt.purpose == Purpose::ExileCost => return Some(d),
            DecisionKind::Priority => g.pass_both(),
            _ => g.choose(Choice(0)),
        }
    }
}

/// The permanents the open question offers.
fn offered(g: &mut Game) -> Vec<Slot> {
    let d = question(g).expect("champion asks");
    let mut offered: Vec<_> = d.about.sorted(|slot| slot);
    offered.sort_unstable();
    offered
}

/// Answers the next question by exiling `slot`.
fn exile(g: &mut Game, slot: Slot) {
    assert!(offered(g).contains(&slot));
    g.pick(Opt::Yes);
    let d = g.current();
    if d.kind == DecisionKind::ChooseObject && d.prompt.purpose == Purpose::ExileCost {
        g.pick_object(slot);
    }
    assert_eq!(zone(g, slot), Zone::Exile);
}

fn decline(g: &mut Game) {
    question(g).expect("champion asks");
    g.pick(Opt::No);
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

fn life(g: &Game) -> i64 {
    g.s.player(g.me).life().into()
}

fn leave(g: &mut Game, slot: Slot, to: Zone, reason: Reason) {
    event::move_one(&mut g.s, &g.t, &mut g.x.events, slot, to, reason).unwrap();
}

/// Another player's creature takes control of the permanent in `slot`.
fn stolen(g: &mut Game, slot: Slot) {
    let thief = g.give(g.them, BEAR.name, Zone::Battlefield);
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let object = g.s.object_ref(slot);
    with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
        let permanent = game.state().permanent(object).unwrap();
        continuous::gain_control(game, resolution, permanent, Duration::Indefinite).unwrap();
    });
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.controller(slot), g.them);
}

/// A champion on the battlefield that exiled a [`GREETER`].
fn championed(g: &mut Game) -> (Slot, Slot) {
    let greeter = mine(g, GREETER.name);
    let champion = enter(g, CHAMPIONING.name);
    exile(g, greeter);
    assert!(question(g).is_none());
    assert_eq!(zone(g, champion), Zone::Battlefield);
    (champion, greeter)
}

/// The card returns as a new object, so its own enters ability triggers.
#[test]
fn the_exiled_card_returns_as_a_new_object_when_the_champion_dies() {
    let mut g = game();
    let (champion, greeter) = championed(&mut g);
    let before = life(&g);
    leave(&mut g, champion, Zone::Graveyard, Reason::Destroy);
    assert_eq!(zone(&g, greeter), Zone::Exile, "the return is a trigger");
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, greeter), Zone::Battlefield);
    assert_eq!(life(&g), before + 1);
}

#[test]
fn the_exiled_card_returns_when_the_champion_is_exiled_or_returned_to_hand() {
    for (to, reason) in [(Zone::Exile, Reason::Exile), (Zone::Hand, Reason::Effect)] {
        let mut g = game();
        let (champion, greeter) = championed(&mut g);
        leave(&mut g, champion, to, reason);
        assert!(question(&mut g).is_none());
        assert_eq!(zone(&g, greeter), Zone::Battlefield, "{to:?}");
    }
}

#[test]
fn declining_sacrifices_the_champion() {
    let mut g = game();
    let greeter = mine(&mut g, GREETER.name);
    let champion = enter(&mut g, CHAMPIONING.name);
    decline(&mut g);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, champion), Zone::Graveyard);
    assert_eq!(zone(&g, greeter), Zone::Battlefield);
}

/// The champion is a Goblin itself, and it can't exile itself. Neither a Bear nor another
/// player's Goblin fits.
#[test]
fn with_nothing_to_exile_nobody_is_asked_and_the_champion_is_sacrificed() {
    let mut g = game();
    mine(&mut g, BEAR.name);
    let theirs = g.give(g.them, GREETER.name, Zone::Battlefield);
    let champion = enter(&mut g, CHAMPIONING.name);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, champion), Zone::Graveyard);
    assert_eq!(zone(&g, theirs), Zone::Battlefield);
}

/// The choice is no target, so shroud does not stop it. A second champion, a creature with
/// changeling and an enchantment that is a Goblin all fit.
#[test]
fn every_other_permanent_of_the_quality_is_offered() {
    let mut g = game();
    let mut fits: Vec<_> = [
        CHAMPIONING.name,
        SHROUDED.name,
        CHANGELING.name,
        BANNER.name,
    ]
    .map(|name| mine(&mut g, name))
    .to_vec();
    fits.sort_unstable();
    mine(&mut g, BEAR.name);
    enter(&mut g, CHAMPIONING.name);
    assert!(g.s.stack().last().unwrap().targets.is_empty());
    assert_eq!(offered(&mut g), fits);
    exile(&mut g, fits[0]);
}

/// The permanent is chosen as the ability resolves, not as it goes on the stack.
#[test]
fn a_permanent_that_enters_before_the_ability_resolves_may_be_exiled() {
    let mut g = game();
    enter(&mut g, CHAMPIONING.name);
    let late = mine(&mut g, GREETER.name);
    assert_eq!(offered(&mut g), [late]);
}

/// The second ability resolves first and returns nothing (CR 702.72b), so the card exiled
/// afterwards stays in exile.
#[test]
fn a_card_exiled_after_the_champion_left_never_returns() {
    let mut g = game();
    let greeter = mine(&mut g, GREETER.name);
    let champion = enter(&mut g, CHAMPIONING.name);
    leave(&mut g, champion, Zone::Hand, Reason::Effect);
    exile(&mut g, greeter);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, greeter), Zone::Exile);
    assert_eq!(zone(&g, champion), Zone::Hand);
}

#[test]
fn declining_after_the_champion_left_sacrifices_nothing() {
    let mut g = game();
    let greeter = mine(&mut g, GREETER.name);
    let champion = enter(&mut g, CHAMPIONING.name);
    leave(&mut g, champion, Zone::Hand, Reason::Effect);
    decline(&mut g);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, champion), Zone::Hand);
    assert_eq!(zone(&g, greeter), Zone::Battlefield);
}

/// The player whose ability it is can't sacrifice a permanent another player controls by now
/// (CR 701.21a), and the question is still about their own permanents.
#[test]
fn a_champion_that_changed_control_is_not_sacrificed() {
    let mut g = game();
    let greeter = mine(&mut g, GREETER.name);
    let champion = enter(&mut g, CHAMPIONING.name);
    stolen(&mut g, champion);
    assert_eq!(offered(&mut g), [greeter]);
    decline(&mut g);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, champion), Zone::Battlefield);
}

#[test]
fn the_exiled_card_returns_to_its_owner_after_the_champion_changed_control() {
    let mut g = game();
    let (champion, greeter) = championed(&mut g);
    stolen(&mut g, champion);
    leave(&mut g, champion, Zone::Graveyard, Reason::Destroy);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, greeter), Zone::Battlefield);
    assert_eq!(g.s.controller(greeter), g.me);
}

#[test]
fn an_exiled_card_that_left_exile_does_not_return() {
    let mut g = game();
    let (champion, greeter) = championed(&mut g);
    leave(&mut g, greeter, Zone::Hand, Reason::Effect);
    leave(&mut g, champion, Zone::Graveyard, Reason::Destroy);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, greeter), Zone::Hand);
}

/// A token ceases to exist in exile, and exiling it is enough to keep the champion.
#[test]
fn an_exiled_token_keeps_the_champion_and_does_not_return() {
    let mut g = game();
    enter(&mut g, MUSTER.name);
    let token = *g.s.battlefield().last().unwrap();
    let champion = enter(&mut g, CHAMPIONING.name);
    assert_eq!(offered(&mut g), [token]);
    g.pick(Opt::Yes);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, champion), Zone::Battlefield);
    assert_eq!(g.s.battlefield().len(), 1);
    leave(&mut g, champion, Zone::Graveyard, Reason::Destroy);
    assert!(question(&mut g).is_none());
    assert!(g.s.battlefield().is_empty());
}

/// The second champion exiles the first, whose card returns. When the second leaves, the first
/// returns and champions again.
#[test]
fn a_champion_exiled_by_another_champions_again_when_it_returns() {
    let mut g = game();
    let (first, greeter) = championed(&mut g);
    let second = enter(&mut g, CHAMPIONING.name);
    assert_eq!(offered(&mut g), [first]);
    exile(&mut g, first);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, greeter), Zone::Battlefield);
    leave(&mut g, second, Zone::Graveyard, Reason::Destroy);
    assert_eq!(offered(&mut g), [greeter]);
    assert_eq!(zone(&g, first), Zone::Battlefield);
    exile(&mut g, greeter);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, first), Zone::Battlefield);
}

/// A token copy of a champion champions for itself, and each returns only its own card.
#[test]
fn a_copy_of_a_champion_keeps_a_link_of_its_own() {
    let mut g = game();
    let (champion, greeter) = championed(&mut g);
    let other = mine(&mut g, SHROUDED.name);
    let mirror = g.give(g.me, MIRROR.name, Zone::Hand);
    g.pick(cast(mirror));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(champion);
    }
    exile(&mut g, other);
    assert!(question(&mut g).is_none());
    let copy = *g.s.battlefield().iter().find(|&&s| s != champion).unwrap();
    leave(&mut g, copy, Zone::Graveyard, Reason::Destroy);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, other), Zone::Battlefield);
    assert_eq!(zone(&g, greeter), Zone::Exile);
    leave(&mut g, champion, Zone::Graveyard, Reason::Destroy);
    assert!(question(&mut g).is_none());
    assert_eq!(zone(&g, greeter), Zone::Battlefield);
}

/// Champion tokens created together stay apart in a large game, which keeps other identical
/// tokens as one stack, because each exiles for itself. Of three, the first exiles a second, whose
/// own ability then has nothing to sacrifice, and the third exiles the first.
#[test]
fn champion_tokens_created_together_each_exile_for_themselves() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    create_tokens_via_rules(&t, &mut s, me, &CHAMPIONING, 3);
    let mut asked = 0;
    let mut x = Scratch::new();
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let answer = match d.kind {
            DecisionKind::YesNo => {
                asked += 1;
                // The ability that asks stays on top of the stack while the question is open.
                let source = s.stack().last().and_then(StackEntry::source);
                if source.is_some_and(|source| s.permanent(source).is_some()) {
                    Opt::Yes
                } else {
                    Opt::No
                }
            }
            DecisionKind::Priority => Opt::Pass,
            // The order of the triggers, and which of the tokens to exile, which are alike.
            _ => {
                apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                continue;
            }
        };
        let at = (0..d.len()).find(|&i| d.candidates.option(Choice(i as u16)) == Some(answer));
        apply(&mut s, &t, &mut x, &mut Replay, Choice(at.unwrap() as u16));
    }
    assert_eq!(asked, 3);
    let left: u64 = s
        .battlefield()
        .iter()
        .map(|&slot| s.multiplicity(slot))
        .sum();
    assert_eq!(left, 1);
}
