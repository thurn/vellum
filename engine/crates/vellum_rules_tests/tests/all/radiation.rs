//! The triggered ability of rad counters ([CR 729.1]) with test-only cards: what a response that
//! takes the counters does to it, whom a copy of it affects, and that only a game with a card that
//! gives rad counters has it, and whom "you gain life rather than lose life from radiation" has
//! gain life. `vellum_cards`' library plays it with a real card.
//!
//! [CR 729.1]: https://yawgatog.com/resources/magic-rules/#R7291

use vellum_card::effect::build::{add_player_counters, copy_spell, lose_life, target};
use vellum_card::{Amount, CounterEffect, Effect, Filter, Replacement, TargetKind, TargetSpec};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, ManaCost, Players, Types};
use crate::facade::layout::Small;
use crate::facade::state::{CounterKind, TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A free instant: "You get two rad counters."
static IRRADIATE: CardDef = vellum_card::card(
    "Test Irradiate",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&add_player_counters(
            Players::You,
            CounterKind::Rad,
            2,
        ))])],
);

/// A free instant: "Remove a rad counter from yourself."
static CLEANSE: CardDef = vellum_card::card(
    "Test Cleanse",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::Counters(
            CounterEffect::RemovePlayerCounters {
                player: Players::You,
                kind: Some(CounterKind::Rad),
                count: Amount::Fixed(1),
                up_to: false,
            },
        ))])],
);

/// A free instant: "You lose 1 life."
static BLEED: CardDef = vellum_card::card(
    "Test Bleed",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&lose_life(Players::You, 1))])],
);

/// A free instant: "Copy target spell or ability."
static MIRROR: CardDef = vellum_card::card(
    "Test Mirror",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::SpellOrAbility, Filter::Any))
            .effect(&copy_spell(target()))])],
);

/// An enchantment: "You gain life rather than lose life from radiation."
static GLOW: CardDef = vellum_card::card(
    "Test Glow",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::GAINS_LIFE_FROM_RADIATION)])],
);

/// An enchantment: "If a player would lose life, they lose twice that much life instead."
static ANGUISH: CardDef = vellum_card::card(
    "Test Anguish",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::multiplies_life_lost(
            Players::EachPlayer,
            2,
        ))])],
);

/// An enchantment: "If an opponent would gain life, that player loses that much life instead."
static REMEDY: CardDef = vellum_card::card(
    "Test Remedy",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::lose_instead_of_gain(
            Players::EachOpponent,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &IRRADIATE, &CLEANSE, &MIRROR, &BLEED, &GLOW, &ANGUISH, &REMEDY,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (10, IRRADIATE.name),
    (4, CLEANSE.name),
    (2, MIRROR.name),
    (1, BLEED.name),
    (3, GLOW.name),
    (1, ANGUISH.name),
    (1, REMEDY.name),
];

/// A game with no card that gives a player rad counters.
static PLAIN_CARDS: CardTable = CardTable::new(&[&LAND, &BLEED]);
const PLAIN_DECK: &Decklist = &[(20, LAND.name), (4, BLEED.name)];

/// The starting player's draw step, with two rad counters on them, `CLEANSE`s in their hand and
/// nonland cards on top of their library, moved on to their main phase, where the ability waits
/// on the stack.
fn irradiated(cleanses: usize) -> (Game, Vec<crate::facade::ids::Slot>) {
    irradiated_beside(cleanses, &[], &[])
}

/// [`irradiated`] with `mine` on the starting player's battlefield and `theirs` on the opponent's.
fn irradiated_beside(
    cleanses: usize,
    mine: &[&str],
    theirs: &[&str],
) -> (Game, Vec<crate::facade::ids::Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for (player, names) in [(g.me, mine), (g.them, theirs)] {
        for name in names {
            g.give(player, name, Zone::Battlefield);
        }
    }
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let me = g.me;
    let hand = (0..cleanses)
        .map(|_| g.give(me, CLEANSE.name, Zone::Hand))
        .collect();
    // An instant to respond with, so that priority is never passed for the player.
    g.give(me, IRRADIATE.name, Zone::Hand);
    for _ in 0..3 {
        g.on_top(me, IRRADIATE.name);
    }
    g.s.add_player_counters(me, CounterKind::Rad, 2).unwrap();
    g.at(me, TurnStep::Draw);
    g.pass_both();
    let _ = g.decide();
    assert_eq!(g.s.turn().step(), TurnStep::PrecombatMain);
    assert_eq!(g.s.stack().len(), 1, "the ability triggered once");
    (g, hand)
}

/// What the player has after the ability resolved: rad counters, life and cards in the graveyard
/// that `spells` of theirs did not put there.
fn after(g: &Game, spells: usize) -> (i64, i64, usize) {
    let me = g.me;
    (
        i64::from(g.s.player_counters_of(me, CounterKind::Rad)),
        i64::from(g.s.player(me).life()),
        g.s.graveyard(me).len() - spells,
    )
}

#[test]
fn radiation_takes_a_life_and_a_counter_for_each_nonland_card() {
    let (mut g, _) = irradiated(0);
    g.pass_both();
    assert_eq!(after(&g, 0), (0, 18, 2));
}

/// The number is read as the ability resolves, so a counter removed in response is not milled for.
#[test]
fn a_counter_removed_in_response_mills_one_card_fewer() {
    let (mut g, cleanses) = irradiated(1);
    g.pick(cast(cleanses[0]));
    g.pass_both();
    g.pass_both();
    assert_eq!(after(&g, 1), (0, 19, 1));
}

/// See [CR 603.4]: "If the ability triggers, it checks the stated condition again as it resolves."
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
#[test]
fn radiation_does_nothing_once_every_rad_counter_is_gone() {
    let (mut g, cleanses) = irradiated(2);
    // Of two equal cards in hand only the lower slot is offered, which is the one given last.
    for cleanse in cleanses.into_iter().rev() {
        g.pick(cast(cleanse));
        g.pass_both();
    }
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(after(&g, 2), (0, 20, 0));
}

/// A copy names the same player as the ability does, though the opponent who made it controls it
/// and has a rad counter too. The copy resolves first and leaves the ability nothing to do.
#[test]
fn an_opponents_copy_irradiates_the_player_whose_phase_began() {
    let (mut g, _) = irradiated(0);
    let them = g.them;
    let mirror = g.give(them, MIRROR.name, Zone::Hand);
    (g.s.add_player_counters(them, CounterKind::Rad, 1)).unwrap();
    g.choose(Choice(0));
    g.pick(cast(mirror));
    g.pass_both();
    assert_eq!(g.s.stack().len(), 2, "the copy is above the ability");
    g.pass_both();
    assert_eq!(after(&g, 0), (0, 18, 2));
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(after(&g, 0), (0, 18, 2));
    assert_eq!(g.s.player_counters_of(them, CounterKind::Rad), 1);
    assert_eq!(g.s.player(them).life(), 20);
    assert_eq!(g.s.graveyard(them).len(), 1, "their instant alone");
}

/// A game with no card that gives a player rad counters has no definition of the ability, and
/// nothing looks for it.
#[test]
fn a_game_without_rad_counters_has_no_radiation() {
    let g = Game::with(&PLAIN_CARDS, PLAIN_DECK, Profile::EXACT);
    assert!(!g.t.can(Capability::Radiation));
    assert!((g.t.radiation_card::<<Small as crate::facade::layout::Layout>::Card>()).is_none());
    let g = Game::with(&CARDS, DECK, Profile::EXACT);
    assert!(g.t.can(Capability::Radiation));
}

/// The counters are removed all the same, and a second such permanent finds no loss to replace.
#[test]
fn life_is_gained_once_rather_than_lost_from_radiation() {
    for glows in [&[GLOW.name][..], &[GLOW.name, GLOW.name]] {
        let (mut g, _) = irradiated_beside(0, glows, &[]);
        g.pass_both();
        assert_eq!(after(&g, 0), (0, 22, 2));
    }
}

/// "You" is the controller of the permanent, not the player who has the rad counters.
#[test]
fn an_opponents_permanent_replaces_no_loss_of_yours() {
    let (mut g, _) = irradiated_beside(0, &[], &[GLOW.name]);
    g.pass_both();
    assert_eq!(after(&g, 0), (0, 18, 2));
}

/// Any loss but that of the ability of rad counters is one as usual.
#[test]
fn other_life_is_still_lost() {
    let (mut g, _) = irradiated_beside(0, &[GLOW.name], &[]);
    let bleed = g.give(g.me, BLEED.name, Zone::Hand);
    g.choose(Choice(0));
    g.current();
    g.main(g.me);
    g.pick(cast(bleed));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 19);
}

/// The player who would lose the life chooses which effect applies first ([CR 616.1]): twice the
/// loss is gained if the loss is doubled first, and once it is a gain nothing doubles it.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[test]
fn the_player_orders_the_gain_and_a_doubled_loss() {
    for (first, life) in [(GLOW.name, 22), (ANGUISH.name, 24)] {
        let (mut g, _) = irradiated_beside(0, &[GLOW.name], &[ANGUISH.name]);
        g.pass_both();
        let d = g.decide();
        assert_eq!(d.kind, DecisionKind::ChooseObject);
        assert_eq!(d.player, g.me);
        let slot =
            g.s.in_zone(Zone::Battlefield)
                .filter(|slot| g.s.name(&g.t, slot) == first)
                .sole();
        g.pick(Opt::Object(slot.expect("on the battlefield")));
        assert_eq!(after(&g, 0), (0, life, 2));
    }
}

/// Each effect applies once, though the loss it doubled becomes a gain and that a loss again
/// ([CR 614.5]): "it gets only one opportunity to affect an event or any modified events that may
/// replace that event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[test]
fn a_doubled_loss_that_becomes_a_loss_again_is_doubled_once() {
    let (mut g, _) = irradiated_beside(0, &[GLOW.name], &[ANGUISH.name, REMEDY.name]);
    g.pass_both();
    let slot =
        g.s.in_zone(Zone::Battlefield)
            .filter(|slot| g.s.name(&g.t, slot) == ANGUISH.name)
            .sole();
    g.decide();
    g.pick(Opt::Object(slot.expect("on the battlefield")));
    assert_eq!(after(&g, 0), (0, 16, 2));
}
