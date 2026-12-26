//! The prevention shields an instruction makes (see [CR 615.1]): "Such effects watch for a damage
//! event that would happen and completely or partially prevent the damage that would be dealt."
//!
//! [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
//!
//! Implements: CR 609.7a, CR 615.3

use vellum_card::prompt::Purpose;
use vellum_card::{
    AbilityIx, Filter, Objects, PreventSide, Prevention, Prompt, Recipients, Words, Zone,
};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::filter::Evaluate;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::stack::delayed_triggers::wait_for_prevention;
use crate::state::{
    ChosenSource, Continuous, DelayedTrigger, Duration, FilterAt, Shield, ShieldFilter,
    ShieldLimit, ShieldRider, ShieldScope, StackEntry, Subject, ZoneKey,
};
use crate::{continuous, interpret::choices};

use super::parts;

/// [`Effect::PreventDamage`](vellum_card::Effect::PreventDamage): a prevention shield on each
/// named player or permanent until end of turn (or until its controller's next turn), players
/// in turn order and then permanents in the order they entered the battlefield ([CR 615.3]): "Such effects last until they're used up
/// or their duration has expired." For "a [filter] source of your choice" the controller
/// chooses the source first, among the eligible objects the filter accepts ([CR 609.7a]):
/// "The source is chosen when the effect is created." With none to choose, no shield begins.
/// All damage to the permanents of a filter is prevented by one shield on the controller
/// ([`ShieldFilter::Permanents`]), which covers those that arrive later too. All damage to or by
/// "creatures target opponent controls" is prevented by one shield on each player named, whose
/// permanents it covers. "By creatures"
/// ([`Prevention::AllFromSources`]) and "that black and/or red sources would deal"
/// ([`Prevention::AllFromAnySource`]) choose no source: each shield reads the filter as damage
/// would be dealt. The outcome is the
/// permanents shielded. With `then`, that ability waits for the shield to prevent damage
/// ([`wait_for_prevention`]), or the shield keeps it and carries it out ([`ShieldFilter::Then`]).
/// A shield for "this combat" ends as the combat phase does.
///
/// [CR 615.3]: https://yawgatog.com/resources/magic-rules/#R6153
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub(crate) fn prevent_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    prevention: Prevention,
    (from, then): (Option<&'static Filter>, Option<AbilityIx>),
    side: PreventSide,
    combat_only: bool,
) -> Result<Outcome<L>, Stop> {
    if prevention == Prevention::AllFromOthersToYouAndYours {
        return linked_shield(run, then.expect("checked prevention rider"));
    }
    let from_all = prevention.covers_each_source();
    let chosen = match from {
        None => None,
        Some(_) if from_all => None,
        Some(filter) => {
            let (game, resolution) = run.resolving();
            let controller = resolution.controller();
            let words = resolution.words(game);
            let candidates = sources(game, &resolution.entry, filter, controller, &words);
            if candidates.is_empty() {
                return Ok(Outcome::NOTHING);
            }
            let prompt = Prompt::new(Purpose::Choose);
            let slot = choices::pick(game, resolution, controller, candidates, prompt)?;
            Some(game.state().object_ref(slot))
        }
    };
    let limit = limit_of(prevention);
    let written = {
        let (game, resolution) = run.resolving();
        FilterAt {
            face: resolution.entry.face(),
            ability: resolution.entry.ability(),
            colors: resolution.words(game).color_changes(),
        }
    };
    let (duration, players_duration) = durations(prevention, run.resolution().controller());
    // "If damage is prevented this way, ..." is kept with the shield, which carries it out. The
    // card table lets only a shield on what would deal the damage have one, and a reflexive
    // ability waits by itself, below.
    let rider = then
        .filter(|_| side == PreventSide::ByToPlayers)
        .map(|ability| {
            let entry = &run.resolution().entry;
            ShieldRider {
                by: entry.object(),
                face: entry.face(),
                ability,
                you: entry.controller(),
            }
        });
    let shield = Shield {
        limit,
        scope: ShieldScope::new(side, combat_only),
        filter: match chosen {
            Some(object) => ShieldFilter::Source(ChosenSource {
                object,
                chosen_by: written,
            }),
            None if from_all => ShieldFilter::Sources(written),
            None => rider.map_or(ShieldFilter::Any, ShieldFilter::Then),
        },
    };
    let (players, permanents) = parts(run, to)?;
    if let Some(players) = players {
        for player in run.state().players_in_turn_order(players) {
            let (game, resolution) = run.resolving();
            let effect = Continuous::Prevent(Subject::Player(player), shield);
            continuous::start(game, resolution, effect, players_duration)?;
        }
        if let Some(then) = then {
            wait_for_prevention(run, then)?;
        }
    }
    let Some(objects) = permanents else {
        return Ok(Outcome::NOTHING);
    };
    // "Prevent all damage that would be dealt to creatures you control this turn": one shield,
    // whose filter is read as damage would be dealt (see CR 611.2c). A shield that is used up,
    // or that has a source chosen for it, is one for each permanent.
    if limit == ShieldLimit::All
        && chosen.is_none()
        && let Objects::All {
            zone: Zone::Battlefield,
            ..
        } = objects
    {
        let shield = Shield {
            filter: ShieldFilter::Permanents(written),
            ..shield
        };
        let (game, resolution) = run.resolving();
        let effect = Continuous::Prevent(Subject::Player(resolution.controller()), shield);
        continuous::start(game, resolution, effect, players_duration)?;
        return Ok(Outcome::acted_on(
            run.state(),
            run.permanents(objects).slots(),
        ));
    }
    // "By creatures target opponent controls": the shield is on the player named, because the
    // target can't be read once the spell has left. It covers the creatures that player controls
    // as damage would be dealt (see CR 611.2c).
    if limit == ShieldLimit::All
        && chosen.is_none()
        && let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players,
            ..
        } = objects
    {
        let shield = Shield {
            filter: ShieldFilter::Permanents(written),
            ..shield
        };
        let named = run.scene().players(*players);
        for player in run.state().players_in_turn_order(named) {
            let (game, resolution) = run.resolving();
            let effect = Continuous::Prevent(Subject::Player(player), shield);
            continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
        }
        return Ok(Outcome::acted_on(
            run.state(),
            run.permanents(objects).slots(),
        ));
    }
    let shielded = run.permanents(objects);
    let mut left = shielded;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let (game, resolution) = run.resolving();
        let effect = Continuous::Prevent(Subject::Object(permanent.into()), shield);
        continuous::start(game, resolution, effect, duration)?;
    }
    Ok(Outcome::acted_on(run.state(), shielded.slots()))
}

/// How long a shield of `prevention` that `controller` makes lasts, on a permanent and on a
/// player. A shield on a player ends with the turn, unless it says how long it lasts.
fn durations(prevention: Prevention, controller: Seat) -> (Duration, Duration) {
    match prevention {
        Prevention::NextTimeThisCombat => (Duration::EndOfCombat, Duration::EndOfTurn),
        Prevention::AllUntilYourNextTurn => {
            let until = Duration::until_your_next_turn(controller);
            (until, until)
        }
        Prevention::All
        | Prevention::AllFromSources
        | Prevention::AllFromAnySource
        | Prevention::AllFromOthersToYouAndYours
        | Prevention::NextTime
        | Prevention::Next(_) => (Duration::EndOfTurn, Duration::EndOfTurn),
    }
}

/// How much damage a shield of `prevention` stops before it is used up.
const fn limit_of(prevention: Prevention) -> ShieldLimit {
    match prevention {
        Prevention::All
        | Prevention::AllFromSources
        | Prevention::AllFromAnySource
        | Prevention::AllFromOthersToYouAndYours
        | Prevention::AllUntilYourNextTurn => ShieldLimit::All,
        Prevention::NextTime | Prevention::NextTimeThisCombat => ShieldLimit::NextTime,
        Prevention::Next(n) => ShieldLimit::Next(n),
    }
}

/// The eligible damage sources `filter` accepts, read for `you` through `words`
/// ([CR 609.7a]): "they may choose a permanent; a spell on the stack (including a permanent
/// spell); any object referred to by an object on the stack, by a replacement or prevention
/// effect that's waiting to apply, or by a delayed triggered ability that's waiting to trigger".
/// Include the resolving entry, which the engine takes off its stack queue to run its body.
/// A slot-based choice can show only a current object. A stale reference never nominates the
/// new object in its slot (see CR 400.7).
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
fn sources<L: Layout>(
    game: &Game<'_, L>,
    resolving: &StackEntry<L>,
    filter: &Filter,
    you: Seat,
    words: &Words,
) -> Bitboard<L::Slot> {
    let s = game.state();
    let mut candidates: Bitboard<L::Slot> = s.battlefield().iter().copied().collect();
    candidates |= s.zone(ZoneKey::Stack);
    let referred = s
        .stack()
        .iter()
        .chain(std::iter::once(resolving))
        .flat_map(StackEntry::object_references)
        .chain(
            s.delayed()
                .iter()
                .flat_map(DelayedTrigger::object_references),
        )
        .chain(s.replacement_references());
    for object in referred.filter(|&object| s.is_current(object)) {
        candidates.insert(object.slot);
    }
    filter.select(s, game.table(), candidates, you, words)
}

/// One spell protects its controller and that player's permanents until cleanup.
fn linked_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
) -> Result<Outcome<L>, Stop> {
    // See CR 608.2b. Read the legal target now. Nothing that happens to it later
    // changes which damage the shield prevents (see CR 615.4).
    let Some(slot) = run.scene().objects(vellum_card::prelude::target()).sole() else {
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
            resolution.entry.face(),
            ability,
        )),
    };
    let effect = Continuous::Prevent(Subject::Player(resolution.controller()), shield);
    continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    Ok(Outcome::NOTHING)
}
