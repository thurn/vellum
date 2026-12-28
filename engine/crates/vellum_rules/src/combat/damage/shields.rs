//! The prevention shields an instruction makes (see [CR 615.1]): "Such effects watch for a damage
//! event that would happen and completely or partially prevent the damage that would be dealt."
//!
//! [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
//!
//! Implements: CR 609.7a, CR 615.3

use vellum_card::prompt::Purpose;
use vellum_card::{
    AbilityIx, ChosenKind, Filter, Follow, Objects, Players, PreventSide, Prevention, Prompt,
    Recipients, SpecIx, Zone,
};

use crate::Resolution;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{Candidates, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::damage::{accepts_source, but_one};
use crate::stack::delayed_triggers::wait_for_prevention;
use crate::state::{
    ChosenSource, Continuous, Duration, FilterAt, LinkedRider, ObjectRef, PlayerRider, ReturnRider,
    Shield, ShieldFilter, ShieldFollow, ShieldLimit, ShieldRider, ShieldScope, SourcePlayerRider,
    SourceRider, Subject, ZoneKey,
};
use crate::table::GameTable;
use crate::{continuous, interpret::choices};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::{Number as _, UnsignedNumber as _};

mod shared_color;

use shared_color::source_sharing_color;

use super::parts;

/// [`Effect::PreventDamage`](vellum_card::Effect::PreventDamage): a prevention shield on each
/// named player or permanent until end of turn (or until its controller's next turn), players
/// in turn order and then permanents in the order they entered the battlefield ([CR 615.3]): "Such effects last until they're used up
/// or their duration has expired." For "a [filter] source of your choice" the controller
/// chooses the source first, among the eligible objects the filter accepts ([CR 609.7a]):
/// "The source is chosen when the effect is created." With none to choose, no shield begins.
/// All damage to the permanents of a filter is prevented by one shield on the controller
/// ([`ShieldFilter::Permanents`], [`ShieldFilter::OtherPermanents`]), which covers those that arrive later too. All damage to or by
/// "creatures target opponent controls" is prevented by one shield on each player named, whose
/// permanents it covers. One that puts counters or gains life for what it prevents keeps that too
/// ([`ShieldFilter::Follows`]). "By creatures"
/// ([`Prevention::AllFromSources`]) and "that black and/or red sources would deal"
/// ([`Prevention::AllFromAnySource`]) choose no source: each shield reads the filter as damage
/// would be dealt, or keeps the color of its controller's choice ([`each_source`]). The outcome is
/// the permanents shielded. With `then`, that ability waits for the shield to prevent damage
/// ([`wait_for_prevention`]), or the shield keeps it and carries it out ([`ShieldFilter::Then`]),
/// or keeps the target for the spell to deal damage to ([`ShieldFilter::DealsTo`]). A spell that deals
/// it to the chosen source's controller keeps that source ([`ShieldFilter::DealsBack`]). An amount of
/// damage "to you and/or permanents you control" is prevented by one shield ([`shared_shield`]), which
/// may keep a chosen source and the target together ([`ShieldFilter::SourceDealsTo`]). A shield on
/// what a target would deal, with a `then`, keeps that object ([`object_shield`]).
/// Damage to anything that a chosen source, or sources of a chosen color, would deal is prevented by
/// one shield too ([`ShieldScope::ToAnything`]).
/// A shield for "this combat" ends as the combat phase does, and one "until your next turn" as that
/// turn begins.
///
/// [CR 615.3]: https://yawgatog.com/resources/magic-rules/#R6153
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
#[allow(clippy::too_many_lines, reason = "one branch for each kind of shield")]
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
    if let Prevention::AllFrom(source) = prevention {
        return from_to_shield(run, source, to);
    }
    if let Prevention::NextAmount(&vellum_card::Amount::Divided { spec, total }) = prevention {
        return divided_shields(run, spec, total, side, combat_only);
    }
    if let Some(outcome) = all_but_one(run, to, side, combat_only)? {
        return Ok(outcome);
    }
    if let Some(Filter::SharesColorWithObjects(of)) = from {
        return source_sharing_color(run, **of, to);
    }
    let from_all = prevention.covers_each_source();
    let chosen = match from {
        None => None,
        Some(_) if from_all => None,
        Some(filter) => {
            let Some(source) = choose_source(run, filter)? else {
                return Ok(Outcome::NOTHING);
            };
            Some(source)
        }
    };
    let limit = limit_of(run, prevention)?;
    // See CR 615.7. There is no next 0 damage to prevent.
    if limit == ShieldLimit::Next(L::Count::default()) {
        return Ok(Outcome::NOTHING);
    }
    let written = {
        let (game, resolution) = run.resolving();
        FilterAt {
            face: resolution.entry.face(),
            ability: resolution.entry.ability(),
            colors: resolution.words(game).color_changes(),
        }
    };
    let any_damage_to = side == PreventSide::To && !combat_only;
    if any_damage_to
        && to.are_everything()
        && let Some(filter) = against_anything(run, chosen, (from, to), written)?
    {
        let scope = ShieldScope::ToAnything;
        return shield_you(
            run,
            Shield {
                limit,
                scope,
                filter,
            },
        );
    }
    if any_damage_to && matches!(limit, ShieldLimit::Next(_)) && to.is_you_and_yours() {
        let source = chosen.map(|object| ChosenSource::new(object, written));
        return shared_shield(run, limit, source, then);
    }
    if side == PreventSide::By
        && let (Recipients::Permanents(object), Some(then)) = (to, then)
    {
        return object_shield(run, object, (limit, combat_only), then);
    }
    let (duration, players_duration) = durations(prevention, run.resolution().controller());
    // "If damage is prevented this way, ..." is kept with the shield, which carries it out. The
    // card table lets only a shield on what would deal the damage have one, or one that puts
    // counters on the permanent it is on. A reflexive ability waits by itself, below.
    let puts_counters = then.is_some_and(|ability| {
        let (game, resolution) = run.resolving();
        let entry = &resolution.entry;
        (game.table.def(entry.card())).puts_prevented(entry.face(), ability)
    });
    let rider = then
        .filter(|_| side == PreventSide::ByToPlayers || puts_counters)
        .map(|ability| {
            let entry = &run.resolution().entry;
            ShieldRider {
                by: entry.object(),
                face: entry.face(),
                ability,
                you: entry.controller(),
            }
        });
    let inline_player_rider = is_inline_player_rider(run, then);
    let shield = Shield {
        limit,
        scope: ShieldScope::new(side, combat_only),
        filter: match chosen {
            Some(source)
                if prevention == Prevention::NextTimeDealtBack
                    && let Some(spell) = run.resolution().entry.spell() =>
            {
                ShieldFilter::DealsBack(ReturnRider { spell, source })
            }
            Some(source)
                if prevention == Prevention::NextTime
                    && matches!(to, Recipients::Players(Players::You))
                    && inline_player_rider
                    && let Some(spell) = run.resolution().entry.spell() =>
            {
                ShieldFilter::SourceDealsToPlayer(SourcePlayerRider::new(
                    spell,
                    source,
                    run.resolution().controller(),
                ))
            }
            Some(object) => ShieldFilter::Source(ChosenSource::new(object, written)),
            None if from_all => match each_source(run, from, to, written)? {
                Some(filter) => filter,
                None => return Ok(Outcome::NOTHING),
            },
            None if let Prevention::AllThen(Follow::Counters(kind)) = prevention => {
                let by = run.resolution().controller();
                ShieldFilter::Follows(ShieldFollow::Counters { kind, by })
            }
            None if let Prevention::NextAndGainLife(_) = prevention => {
                ShieldFilter::Follows(ShieldFollow::GainLifeBy(run.resolution().controller()))
            }
            None => kept(run, rider, then, to, limit),
        },
    };
    let (players, permanents) = parts(run, to)?;
    if let Some(players) = players {
        for player in run.state().players_in_turn_order(players) {
            let (game, resolution) = run.resolving();
            let effect = Continuous::Prevent(Subject::Player(player), shield);
            continuous::start(game, resolution, effect, players_duration)?;
        }
        // A shield for an amount or a chosen-source `IF_PREVENTED` shield keeps what it does
        // itself (see CR 615.5, see CR 615.7); only one for the next time has a reflexive ability
        // wait for it.
        if let Some(then) = then
            && !matches!(limit, ShieldLimit::Next(_))
            && !matches!(shield.filter, ShieldFilter::SourceDealsToPlayer(_))
        {
            wait_for_prevention(run, then)?;
        }
    }
    let Some(objects) = permanents else {
        return Ok(Outcome::NOTHING);
    };
    if limit == ShieldLimit::All && chosen.is_none() {
        let source = run.resolution().entry.object();
        let filter = match (objects, source) {
            (Objects::Other(_), Some(object)) => {
                ShieldFilter::OtherPermanents(ChosenSource::new(object, written))
            }
            _ if prevention == Prevention::AllThen(Follow::GainLife) => {
                ShieldFilter::Follows(ShieldFollow::GainLife(written))
            }
            _ => ShieldFilter::Permanents(written),
        };
        let shield = Shield { filter, ..shield };
        if let Some(outcome) = cover_permanents(run, objects, shield)? {
            return Ok(outcome);
        }
    }
    shield_objects(
        run,
        objects,
        shield,
        duration,
        side == PreventSide::By && chosen.is_none(),
    )
}

/// Creates one per-target prevention shield for each legal target's announced share (see
/// [CR 615.1], see [CR 601.2d], see [CR 608.2b]): "Illegal targets, if any, won't be affected by
/// parts of a resolving spell's effect for which they're illegal." The share assigned to an
/// illegal target is lost.
///
/// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
/// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[cold]
#[inline(never)]
fn divided_shields<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spec: vellum_card::SpecIx,
    total: vellum_card::DividedTotal,
    side: PreventSide,
    combat_only: bool,
) -> Result<Outcome<L>, Stop> {
    let mut remaining = match total {
        vellum_card::DividedTotal::Fixed(n) => L::Count::from(n),
        vellum_card::DividedTotal::X => run.resolution().entry.x,
        vellum_card::DividedTotal::Of(_) => {
            let resolution = run.resolution();
            crate::casting::announced_total(&resolution.entry, &resolution.damage_shares, spec)
        }
    };
    let allocated = {
        let resolution = run.resolution();
        let legal = &run.scene().registers.legal;
        let mut allocated: L::Queue<_, { crate::state::TARGETS }> = Default::default();
        let mut targets = crate::state::placed(resolution.entry.targets.as_slice())
            .filter(|&(_, target)| target.spec() == spec)
            .peekable();
        while let Some((place, target)) = targets.next() {
            let announced = resolution.damage_shares.get(place);
            let share = if targets.peek().is_none() {
                remaining
            } else {
                announced.max(L::Count::ONE)
            };
            remaining -= share;
            if legal.contains(place) && share > L::Count::default() {
                allocated.push_bounded((target, share));
            }
        }
        allocated
    };
    let mut shielded = Bitboard::EMPTY;
    for &(target, share) in allocated.as_slice() {
        let shield = Shield {
            limit: ShieldLimit::Next(share),
            scope: ShieldScope::new(side, combat_only),
            filter: ShieldFilter::Any,
        };
        let subject = if let Some(player) = target.as_player() {
            Subject::Player(player)
        } else {
            let object = target.as_object().expect("a permanent target");
            shielded.insert(object.slot);
            Subject::Object(object)
        };
        let (game, resolution) = run.resolving();
        continuous::start(
            game,
            resolution,
            Continuous::Prevent(subject, shield),
            Duration::EndOfTurn,
        )?;
    }
    Ok(Outcome::acted_on(run.state(), shielded))
}

/// What a shield with no source chosen keeps: the `rider` it carries out itself, what its spell or
/// its ability's source deals with what it prevents ([`deals_on`]), or nothing.
fn kept<L: Layout>(
    run: &Run<'_, '_, L>,
    rider: Option<ShieldRider<L>>,
    then: Option<AbilityIx>,
    to: Recipients,
    limit: ShieldLimit<L>,
) -> ShieldFilter<L> {
    match (rider, then, to) {
        (Some(rider), ..) => ShieldFilter::Then(rider),
        (None, Some(ability), Recipients::Permanents(_)) => {
            deals_on(run, SpecIx::new(1), ability, None)
        }
        // "The next X damage that would be dealt to you", dealt back to a target. A reflexive
        // ability follows only a shield for the next time (see [`prevent_instruction`]).
        (None, Some(ability), Recipients::Players(Players::You))
            if matches!(limit, ShieldLimit::Next(_)) =>
        {
            deals_on(run, SpecIx::new(0), ability, None)
        }
        (None, ..) => ShieldFilter::Any,
    }
}

/// Starts `shield` on `objects`. A shield on damage a targeted object would deal can name a spell
/// on the stack as well as a permanent (see CR 615.1a), so when `target_may_be_spell` holds we
/// read the target object directly instead of filtering to the battlefield.
fn shield_objects<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    shield: Shield<L>,
    duration: Duration,
    target_may_be_spell: bool,
) -> Result<Outcome<L>, Stop> {
    if target_may_be_spell && matches!(objects, Objects::Target(_)) {
        let shielded = run.scene().objects(objects);
        let table = run.game().table;
        let order = run.state().in_game_order(table, shielded)?;
        for &slot in order.as_slice() {
            let (game, resolution) = run.resolving();
            let object = game.state().object_ref(slot);
            let effect = Continuous::Prevent(Subject::Object(object), shield);
            continuous::start(game, resolution, effect, duration)?;
        }
        return Ok(Outcome::acted_on(run.state(), shielded));
    }
    if shield.limit == ShieldLimit::NextTime
        && let Some(one) = crate::zones::tokens::stack::that_one(run, objects)?
    {
        let (game, resolution) = run.resolving();
        let of = Subject::Object(game.state().object_ref(one));
        continuous::start(game, resolution, Continuous::Prevent(of, shield), duration)?;
        return Ok(Outcome::acted_on(run.state(), Bitboard::single(one)));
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

/// "The next time target creature would deal damage this turn, prevent that damage. You gain life
/// equal to the damage prevented this way", or "Prevent all damage target spell would deal this
/// turn. [...]": one shield for the controller about the damage of that object
/// ([`ShieldFilter::ByObject`]), which carries out the ability `then`.
#[cold]
#[inline(never)]
fn object_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    object: Objects,
    (limit, combat_only): (ShieldLimit<L>, bool),
    then: AbilityIx,
) -> Result<Outcome<L>, Stop> {
    let shielded = run.scene().objects(object);
    let entry = &run.resolution().entry;
    let (Some(slot), Some(by)) = (shielded.sole(), entry.spell().or(entry.object())) else {
        return Ok(Outcome::NOTHING);
    };
    let (you, face) = (entry.controller(), entry.face());
    let object = run.state().object_ref(slot);
    let shield = Shield {
        limit,
        scope: ShieldScope::new(PreventSide::By, combat_only),
        filter: ShieldFilter::ByObject(LinkedRider::new(by, object, face, then)),
    };
    let (game, resolution) = run.resolving();
    let effect = Continuous::Prevent(Subject::Player(you), shield);
    continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    Ok(Outcome::acted_on(run.state(), shielded))
}

/// What a shield asks of every source of damage, with no source chosen: the filter `from`, read
/// where it is `written` as damage would be dealt, or the color that its controller chooses now for
/// "sources of the color of your choice" (see CR 608.2d). An instruction before this one may have
/// chosen the color. The shield keeps the color itself, as the resolution that chose it ends, and the
/// creature type that the source of the ability chose. None where it chose none.
fn each_source<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Option<&'static Filter>,
    to: Recipients,
    written: FilterAt,
) -> Result<Option<ShieldFilter<L>>, Stop> {
    // "A creature of the chosen type": the type that the source of the ability chose, which may have
    // left (see CR 608.2h). With no type chosen, the shield is about no creature.
    if from.is_some_and(Filter::is_creature_of_the_chosen_type) {
        let source = run.resolution().entry.object();
        let chosen =
            source.and_then(|source| (run.state()).chosen_by(source, ChosenKind::CreatureType));
        return Ok(match chosen {
            Some(ChosenValue::CreatureType(kind)) => Some(ShieldFilter::OfCreatureType(kind)),
            _ => None,
        });
    }
    if from != Some(&Filter::Chosen(ChosenKind::Color)) {
        return Ok(Some(ShieldFilter::Sources(written)));
    }
    if let Some(ChosenValue::Color(color)) = run.chosen_value() {
        return Ok(Some(ShieldFilter::OfColor(color)));
    }
    let (_, permanents) = parts(run, to)?;
    let about = permanents.map_or(Bitboard::EMPTY, |objects| run.permanents(objects).slots());
    let you = run.resolution().controller();
    let (game, resolution) = run.resolving();
    let value = choices::catalog(game, resolution, you, ChosenKind::Color, about)?;
    run.remember_chosen(value);
    let ChosenValue::Color(color) = value else {
        unreachable!("a color is chosen as a color")
    };
    Ok(Some(ShieldFilter::OfColor(color)))
}

/// What one shield for damage to every player and permanent is against, or none where an instruction of
/// that kind makes a shield for each player: the source `chosen` for it, or every source of the color
/// its controller chooses now.
fn against_anything<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chosen: Option<ObjectRef<L>>,
    (from, to): (Option<&'static Filter>, Recipients),
    written: FilterAt,
) -> Result<Option<ShieldFilter<L>>, Stop> {
    if let Some(object) = chosen {
        return Ok(Some(ShieldFilter::Source(ChosenSource::new(
            object, written,
        ))));
    }
    if from == Some(&Filter::Chosen(ChosenKind::Color)) {
        return each_source(run, from, to, written);
    }
    Ok(None)
}

/// Starts `shield` for this turn, kept for the controller of the spell or ability.
fn shield_you<L: Layout>(run: &mut Run<'_, '_, L>, shield: Shield<L>) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let effect = Continuous::Prevent(Subject::Player(resolution.controller()), shield);
    continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    Ok(Outcome::NOTHING)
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
        | Prevention::AllFrom(_)
        | Prevention::AllFromSources
        | Prevention::AllFromAnySource
        | Prevention::AllFromOthersToYouAndYours
        | Prevention::AllThen(_)
        | Prevention::NextTime
        | Prevention::NextTimeDealtBack
        | Prevention::NextTimeFromSources
        | Prevention::Next(_)
        | Prevention::NextAndGainLife(_)
        | Prevention::NextAmount(_) => (Duration::EndOfTurn, Duration::EndOfTurn),
    }
}

/// Starts one shield for all damage to or by the permanents `objects` names by a filter, which is
/// read as damage would be dealt (see CR 611.2c). None if `objects` names no such group: a shield
/// that is used up, or that has a source chosen for it, is one for each permanent.
///
/// "Other creatures" is every creature but the source of the ability, which the shield keeps
/// ([`ShieldFilter::OtherPermanents`]). "Creatures you control" is on the controller. "Creatures target opponent controls" is on the
/// player named, because the target can't be read once the spell has left, and it covers what that
/// player controls.
fn cover_permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    shield: Shield<L>,
) -> Result<Option<Outcome<L>>, Stop> {
    let group = if let Objects::Other(of) = objects {
        *of
    } else {
        objects
    };
    let players = if let Objects::All {
        zone: Zone::Battlefield,
        ..
    } = group
    {
        Players::You
    } else if let Objects::InZoneOf {
        zone: Zone::Battlefield,
        players,
        ..
    } = group
    {
        *players
    } else {
        return Ok(None);
    };
    let on = run.scene().players(players);
    for player in run.state().players_in_turn_order(on) {
        let (game, resolution) = run.resolving();
        let effect = Continuous::Prevent(Subject::Player(player), shield);
        continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    }
    Ok(Some(Outcome::acted_on(
        run.state(),
        run.permanents(objects).slots(),
    )))
}

/// "Prevent all combat damage that would be dealt by creatures other than target creature": one
/// shield on the controller, which covers every permanent the filter of `base` accepts as it
/// would deal damage, one that arrives later too (see CR 611.2c), but never the object in
/// `excluded` now. The same creature after it has left and come back is a new object, which is
/// covered (see CR 400.7).
#[cold]
#[inline(never)]
fn all_but_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    side: PreventSide,
    combat_only: bool,
) -> Result<Option<Outcome<L>>, Stop> {
    let Some((base, excluded)) = but_one(to).filter(|_| side == PreventSide::By) else {
        return Ok(None);
    };
    let Some(excluded) = run.scene().objects(excluded).sole() else {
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
        filter: ShieldFilter::Linked(crate::state::LinkedRider::new(
            by,
            game.state().object_ref(excluded),
            entry.face(),
            ability,
        )),
    };
    let effect = Continuous::Prevent(Subject::Player(resolution.controller()), shield);
    continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    Ok(Some(Outcome::acted_on(run.state(), covered)))
}

/// Whether `then` is an `IF_PREVENTED` rider handled by [`ShieldFilter::SourceDealsToPlayer`]
/// (`gains_prevented` or `deals_prevented`), rather than a reflexive trigger that waits via
/// [`wait_for_prevention`].
fn is_inline_player_rider<L: Layout>(run: &mut Run<'_, '_, L>, then: Option<AbilityIx>) -> bool {
    let Some(ability) = then else {
        return false;
    };
    let (game, resolution) = run.resolving();
    let def = game.table.def(resolution.entry.card());
    let key = (resolution.entry.face(), ability);
    def.gains_prevented() == Some(key) || def.deals_prevented() == Some(key)
}

/// Where the ability that is resolving is among its face's own abilities: a spell's too, which
/// its stack entry doesn't name.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face that is resolving"
)]
fn resolving_index<L: Layout>(t: &GameTable, resolution: &Resolution<'_, L>) -> Option<AbilityIx> {
    let face = t.def(resolution.entry.card()).face(resolution.entry.face());
    let index = (face.abilities.iter()).position(|a| std::ptr::eq(a, resolution.ability))?;
    u8::try_from(index).ok().map(AbilityIx::new)
}

/// "Prevent the next X damage that would be dealt to you and/or permanents you control this turn", or
/// only that a `source` of the controller's choice would deal: one shield on the controller
/// ([`ShieldScope::ToYours`]), which damage to any of them uses up (see CR 615.7), and what its spell
/// deals with it.
#[cold]
#[inline(never)]
fn shared_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    limit: ShieldLimit<L>,
    source: Option<ChosenSource<L>>,
    then: Option<AbilityIx>,
) -> Result<Outcome<L>, Stop> {
    let filter = then.map_or_else(
        || against(source),
        |ability| deals_on(run, SpecIx::new(0), ability, source),
    );
    let shield = Shield {
        limit,
        scope: ShieldScope::ToYours,
        filter,
    };
    shield_you(run, shield)
}

/// The filter of a shield that does nothing about the damage it prevents: against `source` alone, or
/// against every source where none was chosen.
fn against<L: Layout>(source: Option<ChosenSource<L>>) -> ShieldFilter<L> {
    source.map_or(ShieldFilter::Any, ShieldFilter::Source)
}

/// The filter of a shield whose spell, or whose ability's source, deals what it prevents to the
/// target at `to_deal`, and which prevents only damage from `source` if one was chosen. It is
/// [`against`] the same damage and deals none where that target is illegal now, since nothing is then
/// done to it (see CR 608.2b). What becomes of the target later matters only as damage would be dealt
/// to it. The source of an ability that has left deals it as it last was (see CR 113.7a).
fn deals_on<L: Layout>(
    run: &Run<'_, '_, L>,
    to_deal: SpecIx,
    ability: AbilityIx,
    source: Option<ChosenSource<L>>,
) -> ShieldFilter<L> {
    let entry = &run.resolution().entry;
    let Some(spell) = entry.spell().or(entry.object()) else {
        return against(source);
    };
    let scene = run.scene();
    if let Some(slot) = scene.objects(Objects::Target(to_deal)).sole() {
        let target = run.state().object_ref(slot);
        if let Some(source) = source {
            return ShieldFilter::SourceDealsTo(SourceRider::new(spell, source.object(), target));
        }
        return ShieldFilter::DealsTo(LinkedRider::new(spell, target, entry.face(), ability));
    }
    let player = scene
        .players(Players::Target(to_deal))
        .in_seat_order()
        .next();
    match (player, source) {
        (None, _) => against(source),
        (Some(player), Some(source)) => ShieldFilter::SourceDealsToPlayer(SourcePlayerRider::new(
            spell,
            source.object(),
            player,
        )),
        (Some(player), None) => ShieldFilter::DealsToPlayer(PlayerRider {
            spell,
            player,
            face: entry.face(),
            ability,
        }),
    }
}

/// How much damage a shield of `prevention` stops before it is used up: for
/// [`Prevention::NextAmount`], the amount as it is now.
fn limit_of<L: Layout>(
    run: &Run<'_, '_, L>,
    prevention: Prevention,
) -> Result<ShieldLimit<L>, Stop> {
    Ok(match prevention {
        Prevention::All
        | Prevention::AllFrom(_)
        | Prevention::AllFromSources
        | Prevention::AllFromAnySource
        | Prevention::AllFromOthersToYouAndYours
        | Prevention::AllThen(_)
        | Prevention::AllUntilYourNextTurn => ShieldLimit::All,
        Prevention::NextTime
        | Prevention::NextTimeDealtBack
        | Prevention::NextTimeFromSources
        | Prevention::NextTimeThisCombat => ShieldLimit::NextTime,
        Prevention::Next(n) | Prevention::NextAndGainLife(n) => ShieldLimit::Next(n.into()),
        Prevention::NextAmount(amount) => ShieldLimit::Next(run.scene().amount(*amount)?),
    })
}

/// Choose among the objects allowed by [CR 609.7a]: "a permanent; a spell on the stack
/// (including a permanent spell); any object referred to by an object on the stack, by a
/// replacement or prevention effect that's waiting to apply, or by a delayed triggered ability
/// that's waiting to trigger (even if that object is no longer in the zone it used to be in);
/// or a face-up object in the command zone."
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub(crate) fn choose_source<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: &Filter,
) -> Result<Option<ObjectRef<L>>, Stop> {
    let (game, resolution) = run.resolving();
    let you = resolution.controller();
    let words = resolution.words(game);
    let s = game.state();
    let (mut current, departed) = s.damage_source_references(Some(&resolution.entry));
    current |= s.battlefield().iter().copied().collect::<Bitboard<_>>();
    current |= s.zone(ZoneKey::Stack);
    current |=
        (s.command_zone() | s.emblem_slots()).filter(|slot| !s.object(slot).face().is_face_down());
    let current = filter.select(s, game.table(), current, you, &words);
    let prompt = Prompt::new(Purpose::Choose);
    if departed.is_empty() {
        if current.is_empty() {
            return Ok(None);
        }
        let slot = choices::pick(game, resolution, you, current, prompt)?;
        return Ok(Some(game.state().object_ref(slot)));
    }

    // A public card can stand for its old self if its new object isn't offered. A returned
    // permanent and the object that left must be separate answers (see CR 400.7). Never
    // point to a hidden card or the empty slot of a token that ceased to exist.
    let mut slots = crate::engine::collapse(s, current);
    let mut represented = Bitboard::EMPTY;
    let mut extra: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for (index, &object) in departed.iter().enumerate() {
        if !accepts_source(s, game.table(), *filter, object, you, &words) {
            continue;
        }
        let slot = object.slot;
        let card = s.object(slot);
        if !current.contains(slot)
            && !departed[..index].iter().any(|other| other.slot == slot)
            && matches!(card.zone(), Zone::Graveyard | Zone::Exile)
            && !card.face().is_face_down()
        {
            slots.insert(slot);
            represented.insert(slot);
        } else {
            let number = L::Count::try_from_usize(index + 1).ok_or_else(Full::here)?;
            extra.push(Opt::Number(number))?;
        }
    }
    let slot = if extra.is_empty() {
        if slots.is_empty() {
            return Ok(None);
        }
        choices::pick_prepared(game, resolution, you, slots, prompt, Bitboard::EMPTY)?
    } else {
        let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
        Candidates::<L>::extend_options(&mut options, slots, |list, slot| {
            list.push(Opt::Object(slot))
        })?;
        let options = options.iter().chain(extra.iter()).copied();
        let chosen = choices::option(
            game,
            resolution,
            you,
            DecisionKind::ChooseObject,
            options,
            prompt,
            Bitboard::EMPTY,
        )?;
        if let Opt::Number(n) = chosen {
            return Ok(Some(departed[n.to_usize() - 1]));
        }
        let Opt::Object(slot) = chosen else {
            unreachable!("only sources were offered");
        };
        crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?
    };
    if represented.contains(slot) {
        return Ok(departed.into_iter().find(|o| o.slot == slot));
    }
    Ok(Some(game.state().object_ref(slot)))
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

/// Captures both source and recipient object identities at resolution and starts one prevention
/// shield per pair on the recipient permanent until end of turn (see CR 615.1a).
fn from_to_shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: Objects,
    to: Recipients,
) -> Result<Outcome<L>, Stop> {
    let Recipients::Permanents(recipient) = to else {
        return Ok(Outcome::NOTHING);
    };
    let mut sources = run.permanents(source);
    let recipients = run.permanents(recipient);
    if sources.is_empty() || recipients.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    while let Some(src) = run.state().next_permanent(&mut sources) {
        let shield = Shield {
            limit: ShieldLimit::All,
            scope: ShieldScope::To,
            filter: ShieldFilter::FromObject(src.into()),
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
