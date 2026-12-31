//! The rollout policy's answers to the questions a permanent asks as it enters, or as an
//! entering creature's trigger resolves: riot's and unleash's additional counter, tribute,
//! graft's move, and the cards discarded for keyword counters. Each reads only what every player
//! sees, and the last also the deciding player's own hand.

use crate::bounded::Quantity as _;
use vellum_engine::card::{Ability, EntryAction, Keywords, Rewrite, Types};
use vellum_engine::decision::Decision;
use vellum_engine::observation::Observation;
use vellum_engine::state::{CounterKind, Zone, ZoneKey};
use vellum_engine::table::{Capability, GameTable};
use vellum_engine::{Choice, Layout, Opt, Seat, TurnStep};

use crate::rollout::Pick;

/// Whether `me` takes the additional counter the entering permanent `d` is about offers
/// ([`vellum_engine::card::Purpose::EntryCounter`], [`vellum_engine::card::Purpose::Riot`]). The counter is taken, except that riot's
/// haste is taken instead for a creature entering in `me`'s first main phase while no creature
/// of an opponent's is untapped to block it, so that it attacks this turn.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the abilities printed on the face of the entering permanent"
)]
pub(in crate::rollout) fn take_counter<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
) -> bool {
    let Some(slot) = d.about.one_per_stack().sole() else {
        return true;
    };
    let Some(card) = obs.card(slot) else {
        return true;
    };
    let face = t.def(card).face(obs.object(slot).face());
    let hasty = face.abilities.iter().any(gives_haste_instead)
        || (t.can(Capability::GrantsEntryChoice) && riot_is_granted(t, obs, me));
    let turn = obs.turn();
    let attacks_now = hasty
        && face.types.contains(Types::CREATURE)
        && turn.active() == me
        && turn.step() == TurnStep::PrecombatMain;
    !attacks_now || blockers_untapped(t, obs, me)
}

/// The kinds of counter that the entering permanent `d` is about gives for the keywords of the cards
/// `d` has its controller discard ([`EntryAction::DiscardForCounters`]). `None` for another question.
/// One that enters as a copy doesn't have the ability on its own face yet, and is taken to give a
/// counter for each keyword that has one.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the abilities printed on the face of the entering permanent"
)]
pub(in crate::rollout) fn kinds_for_discards<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<&'static [CounterKind]> {
    if !d.prompt.discards_any_number() {
        return None;
    }
    let slot = d.about.one_per_stack().sole()?;
    let face = t.def(obs.card(slot)?).face(obs.object(slot).face());
    let listed = face.abilities.iter().find_map(|ability| {
        if let Rewrite::ForEach {
            action: EntryAction::DiscardForCounters(kinds),
            ..
        } = ability.replacement()?.rewrite
        {
            Some(kinds)
        } else {
            None
        }
    });
    Some(listed.unwrap_or(CounterKind::ALL))
}

/// The answer to a discard of any number of cards for a counter of each of `kinds` whose keyword one
/// of them has: the card that adds the most kinds to those of the cards `me` has picked, and the end
/// once none adds any. The cards picked are the creature cards in `me`'s hand that `d` no longer
/// offers. It offers identical cards as the first of them, so a copy after that one is not picked.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed types and keywords of cards in the hand"
)]
pub(in crate::rollout) fn discard_for_counters<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
    kinds: &[CounterKind],
    pick: &mut Pick<'_, '_>,
) -> Choice {
    let offered: Vec<_> = (d.candidates.options())
        .filter_map(|option| match option {
            Opt::Object(slot) => Some(slot),
            _ => None,
        })
        .collect();
    let mut have = Keywords::NONE;
    let hand = obs.zone(ZoneKey::Of(me, Zone::Hand));
    for slot in obs.shown().unstacked(hand).sorted(|slot| slot) {
        if let Some(card) = obs.card(slot)
            && !(offered.iter()).any(|&first| first <= slot && obs.card(first) == Some(card))
            && t.def(card).front().types.contains(Types::CREATURE)
        {
            have = have.union(t.def(card).front().keywords);
        }
    }
    pick.choose_fixed(d, |c| {
        let Some(slot) = c.object() else {
            return Some(0);
        };
        let keywords = t.def(obs.card(slot)?).front().keywords;
        let adds = kinds.iter().map(|kind| kind.keywords());
        let adds =
            adds.filter(|&one| !one.is_empty() && keywords.contains(one) && !have.contains(one));
        // Below the end, which scores 0, for a card that adds none.
        Some(i32::try_from(adds.count()).map_or(0, |n| if n == 0 { -1 } else { n }))
    })
}

/// Whether `ability` offers a counter as its permanent enters and gives keywords instead, as
/// riot gives haste.
fn gives_haste_instead(ability: &Ability) -> bool {
    ability.replacement().is_some_and(
        |r| matches!(r.rewrite, Rewrite::MayAddCounter { otherwise, .. } if !otherwise.is_empty()),
    )
}

/// Whether a permanent `me` controls has an ability that grants riot, as "Other Spiders you
/// control have riot." does. The entering permanent's own face doesn't show a granted riot.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the abilities a permanent's printed face grants"
)]
fn riot_is_granted<L: Layout>(t: &GameTable, obs: Observation<'_, L>, me: Seat) -> bool {
    obs.battlefield().iter().any(|&slot| {
        obs.controller(slot) == me
            && obs.card(slot).is_some_and(|card| {
                t.def(card)
                    .face(obs.object(slot).face())
                    .grants
                    .iter()
                    .any(gives_haste_instead)
            })
    })
}

/// Whether an opponent of `me` controls an untapped creature.
fn blockers_untapped<L: Layout>(t: &GameTable, obs: Observation<'_, L>, me: Seat) -> bool {
    obs.battlefield().iter().any(|&slot| {
        obs.controller(slot) != me
            && !vellum_engine::tapped_bars_block(obs.shown(), t, slot)
            && obs.derived(slot).types.contains(Types::CREATURE)
    })
}

/// Whether `me` moves a counter onto the permanent `d` is about
/// ([`vellum_engine::card::Purpose::Graft`]): only onto a permanent `me` controls.
pub(in crate::rollout) fn graft<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
) -> bool {
    d.about
        .one_per_stack()
        .sole()
        .is_some_and(|slot| obs.controller(slot) == me)
}

/// Whether `me`, the opponent chosen for the tribute of the entering creature `d` is about,
/// pays it ([`vellum_engine::card::Purpose::Tribute`]): the creature enters with
/// [`vellum_engine::card::Prompt::count`] more +1/+1 counters if `me` pays, and its "if tribute
/// wasn't paid" ability happens if `me` declines. `me` declines when paying would make the
/// creature's power greater than the greatest power among `me`'s creatures, so that `me` can
/// still block or race it; otherwise `me` pays. Reads the creature's printed power, which every
/// player sees as it enters.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed power of the entering creature"
)]
pub(in crate::rollout) fn tribute<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    me: Seat,
) -> bool {
    let Some(slot) = d.about.one_per_stack().sole() else {
        return true;
    };
    let Some(card) = obs.card(slot) else {
        return true;
    };
    let power = t
        .def(card)
        .face(obs.object(slot).face())
        .power
        .map_or(0, i64::from);
    let paid = power + i64::from(d.prompt.count);
    let greatest = obs
        .battlefield()
        .iter()
        .filter(|&&p| obs.controller(p) == me && obs.derived(p).types.contains(Types::CREATURE))
        .map(|&p| { obs.derived(p).power }.quantity_i64())
        .max();
    greatest.is_some_and(|greatest| paid <= greatest)
}
