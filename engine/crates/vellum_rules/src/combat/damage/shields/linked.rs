//! The shields that keep the object they are about: the one a target or a permanent is left out of
//! or linked to, the one on the next damage of the ability's source, and those from one object to
//! another; and how long each shield lasts.
//!
//! Implements: none. The parent module declares the rules of shields.

use vellum_card::{AbilityIx, Effect, Objects, PreventSide, Prevention, Recipients, Zone};

use super::parts;
use crate::Resolution;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::damage::{but_one, number_of};
use crate::state::{Continuous, Duration, Shield, ShieldFilter, ShieldLimit, ShieldScope, Subject};
use crate::table::GameTable;

use super::limit_of;

/// How long a shield of `prevention` that `controller` makes lasts, on a permanent and on a
/// player. A shield on a player ends with the turn, unless it says how long it lasts.
pub(super) fn durations(prevention: Prevention, controller: Seat) -> (Duration, Duration) {
    match prevention {
        Prevention::NextTimeThisCombat => (Duration::EndOfCombat, Duration::EndOfTurn),
        Prevention::AllThisCombat => (Duration::EndOfCombat, Duration::EndOfCombat),
        Prevention::AllUntilYourNextTurn => {
            let until = Duration::until_your_next_turn(controller);
            (until, until)
        }
        Prevention::AllWhileSourceRemains => (Duration::WhileSourceHere, Duration::WhileSourceHere),
        Prevention::All
        | Prevention::AllFrom(_)
        | Prevention::NextFrom(..)
        | Prevention::AllFromSources
        | Prevention::AllFromAnySource
        | Prevention::AllFromOthersToYouAndYours
        | Prevention::AllThen(_)
        | Prevention::CausedByTargeting
        | Prevention::NextTime
        | Prevention::NextTimeAllBut(_)
        | Prevention::NextTimeHalfRoundedDown
        | Prevention::OfThisDamage(_)
        | Prevention::NextTimeDealtBack
        | Prevention::NextTimeDealtBackIf(_)
        | Prevention::NextTimeFromSources
        | Prevention::NextTimeThen(_)
        | Prevention::Next(_)
        | Prevention::NextAndGainLife(_)
        | Prevention::NextAmount(_) => (Duration::EndOfTurn, Duration::EndOfTurn),
    }
}

/// "Prevent all combat damage that would be dealt by creatures other than target creature": one
/// shield on the controller, which covers every permanent the filter of `base` accepts as it
/// would deal damage, one that arrives later too (see CR 611.2c), but never the object in
/// `excluded` now. The same creature after it has left and come back is a new object, which is
/// covered (see CR 400.7).
#[cold]
#[inline(never)]
pub(super) fn all_but_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    side: PreventSide,
    combat_only: bool,
    made_by: &Effect,
) -> Result<Option<Outcome<L>>, Stop> {
    let Some((base, excluded)) = but_one(to).filter(|_| side == PreventSide::By) else {
        return Ok(None);
    };
    let excluded = run.scene().objects(excluded);
    let Some(excluded) = run.state().each_token(excluded).sole() else {
        return Ok(None);
    };
    let every = Objects::All {
        zone: Zone::Battlefield,
        filter: *base,
    };
    let mut covered = run.permanents(every).slots();
    covered.remove(excluded);
    let (game, resolution) = run.resolving();
    let entry = &resolution.entry;
    let (Some(by), Some(ability)) = (entry.object(), resolving_index(game.table, resolution))
    else {
        return Ok(None);
    };
    let shield = Shield {
        limit: ShieldLimit::All,
        scope: ShieldScope::new(side, combat_only),
        filter: ShieldFilter::Linked(
            crate::state::LinkedRider::new(
                by,
                game.state().object_ref(excluded),
                resolution.text().1,
                ability,
            )
            .made_by(number_of(resolution.ability, made_by)),
        ),
    };
    let effect = Continuous::Prevent(Subject::Player(resolution.controller()), shield);
    continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    Ok(Some(Outcome::acted_on(run.state(), covered)))
}

/// One spell protects its controller and that player's permanents until cleanup.
pub(super) fn linked_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
) -> Result<Outcome<L>, Stop> {
    // See CR 608.2b. Read the legal target now. Nothing that happens to it later
    // changes which damage the shield prevents (see CR 615.4).
    let target = run.scene().objects(vellum_card::prelude::target());
    let Some(slot) = run.state().each_token(target).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let Some(spell) = resolution.entry.spell() else {
        return Ok(Outcome::NOTHING);
    };
    let shield = Shield {
        limit: ShieldLimit::All,
        scope: ShieldScope::To,
        filter: ShieldFilter::Linked(crate::state::LinkedRider::new(
            spell,
            game.state().object_ref(slot),
            resolution.text().1,
            ability,
        )),
    };
    let effect = Continuous::Prevent(Subject::Player(resolution.controller()), shield);
    continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    Ok(Outcome::NOTHING)
}

/// A shield on each player of `to` against the next damage of the ability's source, as that object
/// is now or was when it left (see CR 608.2h). It prevents part of that damage alone, and there
/// is none for 0.
#[cold]
#[inline(never)]
pub(super) fn this_damage_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    prevention: Prevention,
) -> Result<Outcome<L>, Stop> {
    let limit = limit_of(run, prevention)?;
    let Some(source) = run.resolution().entry.object() else {
        return Ok(Outcome::NOTHING);
    };
    if limit == ShieldLimit::NextTimeUpTo(L::Count::default()) {
        return Ok(Outcome::NOTHING);
    }
    let (players, _) = parts(run, to)?;
    if let Some(players) = players {
        for player in run.state().players_in_turn_order(players) {
            let shield = Shield {
                limit,
                scope: ShieldScope::To,
                filter: ShieldFilter::FromObject(source),
            };
            let (game, resolution) = run.resolving();
            let effect = Continuous::Prevent(Subject::Player(player), shield);
            continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
        }
    }
    Ok(Outcome::NOTHING)
}

/// Captures both source and recipient object identities at resolution and starts one prevention
/// shield per pair on the recipient permanent until end of turn (see CR 615.1a).
pub(super) fn from_to_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    sources: Bitboard<L::Slot>,
    limit: ShieldLimit<L>,
    to: Recipients,
) -> Result<Outcome<L>, Stop> {
    let Recipients::Permanents(recipient) = to else {
        return Ok(Outcome::NOTHING);
    };
    let recipients = run.permanents(recipient);
    if sources.is_empty() || recipients.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    // One shield is against the damage of every token of a stack.
    for src in sources.one_per_stack().sorted(|slot| slot) {
        let shield = Shield {
            limit,
            scope: ShieldScope::To,
            filter: ShieldFilter::FromObject(run.state().object_ref(src)),
        };
        let mut left = recipients;
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let (game, resolution) = run.resolving();
            let effect = Continuous::Prevent(Subject::Object(permanent.into()), shield);
            continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
        }
    }
    Ok(Outcome::acted_on(run.state(), recipients.slots()))
}

/// Where the ability that is resolving is among its face's own abilities: a spell's too, which
/// its stack entry doesn't name.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face that is resolving"
)]
fn resolving_index<L: Layout>(t: &GameTable, resolution: &Resolution<'_, L>) -> Option<AbilityIx> {
    let (card, face, _) = resolution.text();
    let face = t.def(card).face(face);
    let index = (face.abilities.iter()).position(|a| std::ptr::eq(a, resolution.ability))?;
    u8::try_from(index).ok().map(AbilityIx::new)
}
