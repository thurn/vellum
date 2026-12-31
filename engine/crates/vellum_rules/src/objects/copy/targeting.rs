//! Copies whose targets the effect names, where [`vellum_card::StackEffect::CopyTargeting`]
//! says "Copy that spell. The copy targets [this]", or "copy that spell for each other creature
//! you control that the spell could target", and [`vellum_card::StackEffect::CopyForEachLegal`]
//! says the latter of the spell's caster. [`vellum_card::StackEffect::CopyForEachPermanentOrPlayer`]
//! says it of a target spell, "for each other permanent or player the spell could target", and
//! [`vellum_card::StackEffect::CopyForOtherOpponents`] has one target chosen for each other
//! opponent.
//!
//! Implements: none. Applies the parent module's rules to copies with their targets given.

use vellum_card::{
    Amount, ManaCost, ModePicks, Objects, Prompt, Purpose, SpecIx, StackEffect, TargetSpec,
};

use super::order::NextAim;
use super::{Copies, departed_original, refuses_copies};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting;
use crate::continuous::rule_change;
use crate::decision::{Candidates, DecisionKind, OPTIONS, Opt};
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, Scene, choices};
use crate::layout::{Layout, Queue as _};
use crate::query::Copiable;
use crate::replacement::extra_spell_copies;
use crate::state::{Shares, StackEntry, StackItem, State, Target, TargetPlace, Zone};
use crate::table::{Capability, GameTable};

/// Who puts the copies on the stack, controls them and orders them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopiedBy {
    /// "Copy that spell", said to the ability's controller.
    AbilityController,
    /// "That player copies that spell": the player who cast it, whom the trigger recorded,
    /// whoever controls it by now.
    Caster,
}

impl CopiedBy {
    fn player<L: Layout>(self, run: &Run<'_, '_, L>) -> Seat {
        match self {
            CopiedBy::AbilityController => run.resolution().entry.controller(),
            CopiedBy::Caster => run.scene().that_player(),
        }
    }
}

/// What each copy of the spell is aimed at.
#[derive(Clone, Copy)]
pub(crate) enum AimedAt {
    /// Each permanent these name.
    Permanents(Objects),
    /// "Each other permanent or player the spell could target".
    EveryOther,
    /// Those of [`StackEffect::PAID_COPY_AMONG`] the controller chooses and pays this much for,
    /// each.
    Paid(ManaCost),
    /// For each opponent whom the original leaves alone, that player or a permanent they control,
    /// as the controller of the copies chooses ([`StackEffect::CopyForOtherOpponents`]).
    OtherOpponents,
}

/// `original` as a spell or ability that `controller` controls and that is not the one on the stack, which
/// the legality of a copy's targets is asked of.
fn probe_of<L: Layout>(original: &StackEntry<L>, controller: Seat) -> StackEntry<L> {
    let mut probe = original.clone();
    if super::hand_to(&mut probe, controller) {
        return probe;
    }
    probe.item = StackItem::Spell {
        object: crate::state::ObjectRef::default(),
        controller,
        card: original.card(),
        face: original.face(),
        costs: original.costs(),
        paid: original.paid(),
    };
    probe
}

/// The spell or ability that is copied: its entry, as it is on the stack at `place` or else as it
/// last was there (see CR 608.2h), and what was announced for it.
struct Original<L: Layout> {
    place: Option<usize>,
    entry: StackEntry<L>,
    /// A spell's copiable values, which an ability has none of.
    what: Copiable<L>,
    modes: ModePicks,
    shares: Shares<L>,
}

impl<L: Layout> Original<L> {
    /// What `of` names, if it is a spell or an ability on the stack or one that has left it.
    fn find(run: &mut Run<'_, '_, L>, of: Objects) -> Option<Self> {
        let Some(place) = place_of(&run.scene(), of) else {
            return departed_original(run, of).map(|row| Original {
                place: None,
                entry: row.entry,
                what: row.copiable,
                modes: row.announced.modes(),
                shares: row.damage_shares,
            });
        };
        let t = run.game().table;
        let s = run.state();
        let entry = s.stack()[place].clone();
        let (what, modes) = match entry.spell() {
            Some(spell) if t.can(Capability::ModalSpells) => {
                (s.copiable(spell.slot), s.spell_modes(spell.slot))
            }
            Some(spell) => (s.copiable(spell.slot), ModePicks::default()),
            None => (Copiable::default(), s.entry_modes(&entry)),
        };
        let shares = if t.can(Capability::DividesDamage) {
            s.stack_shares(place)
        } else {
            Shares::default()
        };
        Some(Original {
            place: Some(place),
            entry,
            what,
            modes,
            shares,
        })
    }
}

/// The spells that `of` names, for an instruction to copy. A trigger on an ability records that
/// ability's source beside its place, and the source may be a spell still on the stack, as that of
/// "When you cast this spell" is: "copy that ability" doesn't name it.
pub(super) fn spells_named<L: Layout>(scene: &Scene<'_, L>, of: Objects) -> Bitboard<L::Slot> {
    if of == Objects::TriggeredOn && scene.subject.info.stack_entry().is_some() {
        return Bitboard::EMPTY;
    }
    scene.objects(of)
}

/// The place on the stack of the first spell or ability that `of` names there.
fn place_of<L: Layout>(scene: &Scene<'_, L>, of: Objects) -> Option<usize> {
    if of == Objects::TriggeredOn
        && let Some(place) = scene.triggered_on_ability()
    {
        return Some(place);
    }
    let (spells, abilities) = (spells_named(scene, of), scene.abilities(of));
    (scene.s.stack().iter().enumerate()).position(|(place, entry)| match entry.spell() {
        Some(spell) => spells.contains(spell.slot),
        None => place < 64 && abilities & (1 << place) != 0,
    })
}

/// The copy of the spell or ability `of` names for each permanent that `to` names, every target of which is
/// that permanent, put on the stack by the player `by` says. It is the spell that made the
/// ability trigger, as it is on the stack or else as it last was there (see CR 608.2h). The new
/// targets must be legal ([CR 707.10c]): "If the player chooses to change some or all of the
/// targets, the new targets must be legal." So a permanent that the copy can't target gets none:
/// [CR 707.10d] says of a copy "for each player or object the spell or ability “could target”"
/// that "if that player or object isn't a legal target for all instances of the word “target”,
/// a copy isn't created for that player or object." The controller chooses the order in which
/// several copies go on the stack ([`super::order::next_target`]). The outcome is the copies.
///
/// Where the caster copies it "for each other Golem that spell could target", "other" leaves out
/// what the original targets. Where `to` is [`Objects::Other`], "each other creature they control"
/// is other than the ability's source, so a creature that the spell was redirected to gets a copy.
///
/// [`AimedAt::EveryOther`] is each permanent and player that both the spell and a copy of it could
/// target: they differ where the copies' controller is not the spell's, as for "target creature you
/// control" or a creature with hexproof. "Other" leaves out what the original targets.
///
/// [`Objects::This`] and [`Objects::Those`] name one permanent, which in a stack of like tokens is
/// one of them. Any other expression names every permanent, and each token of a stack.
///
/// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
/// [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d
///
/// What a spell "could target" is asked of its own controller, so that "target creature an
/// opponent controls" means their opponent, whoever controls the copies.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
    to: AimedAt,
    by: CopiedBy,
) -> Result<Outcome<L>, Stop> {
    let (mut named, every) = match to {
        AimedAt::Permanents(to) => (
            run.permanents(to),
            !matches!(to, Objects::This | Objects::Those),
        ),
        AimedAt::Paid(_) => (run.permanents(StackEffect::PAID_COPY_AMONG), true),
        AimedAt::EveryOther => (run.state().permanents_in(Bitboard::EMPTY), true),
        AimedAt::OtherOpponents => (run.state().permanents_in(Bitboard::EMPTY), false),
    };
    let Some(found) = Original::find(run, of) else {
        return Ok(Outcome::NOTHING);
    };
    let Original {
        place,
        entry: original,
        what,
        modes,
        shares,
    } = found;
    if refuses_copies(run.game().table, &original) || original.targets.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let controller = by.player(run);
    let t = run.game().table;
    // EveryOther checks the original separately in every_other. Its probe checks the
    // copy's targets under the player who will control it (CR 707.10d).
    let judge = if every && !matches!(to, AimedAt::EveryOther) {
        original.controller()
    } else {
        controller
    };
    let probe = probe_of(&original, judge);
    // An ability's targets are asked of its source, which its copies keep (see CR 707.10b).
    let is_spell = original.spell().is_some();
    let qualities = (is_spell && rule_change::asks_what_targets(t))
        .then(|| rule_change::Qualities::copied(what, t));
    let left_out = targeted_already(run.state(), &probe, to, by);
    let mut players = PlayerSet::NOBODY;
    let chosen = casting::chosen_type::of_spell(run.state(), t, original.spell());
    let itself = casting::Itself::copy(is_spell, qualities)
        .naming_triggered_on(&probe)
        .choosing(chosen);
    if matches!(to, AimedAt::EveryOther)
        && let Some(place) = place
    {
        let others = every_other(run.state(), t, (&original, place), (&probe, modes, itself));
        named = run.state().permanents_in(others.objects);
        players = others.players;
    }
    // Each target of `left` is one permanent alone: a token that is split off its stack, so that
    // the copy acts on that one.
    let mut left = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut named) {
        let slot = permanent.slot();
        if legal_as_every_target(run.state(), t, (&original, &probe), modes, itself, slot) {
            loop {
                let (game, _) = run.resolving();
                let one = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
                if one != slot || !left_out.contains(slot) {
                    left.insert(one);
                }
                if !every || one == slot {
                    break;
                }
            }
        }
        if !every {
            break;
        }
    }
    if let AimedAt::Paid(cost) = to {
        left = paid_for(run, controller, left, cost)?;
    }
    if matches!(to, AimedAt::OtherOpponents) {
        let could = every_target(run.state(), t, (&original, &probe), modes, itself);
        (left, players) = one_for_each_other_opponent(run, controller, &original, &could)?;
    }
    let copies = Copies {
        count: run.scene().amount(Amount::Fixed(1))?,
        controller,
        addition: None,
        loyalty: None,
        words: run.state().entry_words(&run.resolution().entry),
        new_targets: false,
    };
    let made = put_each(
        run,
        &copies,
        (original, what, modes, &shares),
        left,
        players,
    )?;
    Ok(Outcome::acted_on(run.state(), made))
}

/// Asks `player` which of `legal` to copy the spell for, and to pay `cost` for each
/// ([`StackEffect::CopyForPaidTargets`]). Only as many can be chosen as the player can pay for,
/// and declining the payment copies for none. What the payment's mana abilities removed from the
/// battlefield gets no copy.
#[cold]
#[inline(never)]
fn paid_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    legal: Bitboard<L::Slot>,
    cost: ManaCost,
) -> Result<Bitboard<L::Slot>, Stop> {
    let (game, resolution) = run.resolving();
    let (s, t) = (&*game.state, game.table);
    let most = casting::payment::most_times(
        s,
        t,
        player,
        cost,
        u32::try_from(s.each_token(legal).count()).unwrap_or(u32::MAX),
    )?;
    if most == 0 {
        return Ok(Bitboard::EMPTY);
    }
    let prompt = Prompt::new(Purpose::Choose).most(u16::try_from(most).unwrap_or(u16::MAX));
    let chosen = choices::pick_up_to(game, resolution, player, legal, 0, most, prompt)?;
    if chosen.is_empty() {
        return Ok(chosen);
    }
    let total = (0..game.state.each_token(chosen).count())
        .fold(ManaCost::NONE, |total, _| total.plus(cost));
    let prompt = Prompt::new(Purpose::MayPay);
    if !casting::payment::may_pay(game, resolution, player, total, prompt, chosen)? {
        return Ok(Bitboard::EMPTY);
    }
    Ok(chosen.filter(|slot| run.state().object(slot).zone() == Zone::Battlefield))
}

/// What `you` choose for a copy of `original` to target, for each other opponent in turn order:
/// that player or a permanent they control ([`StackEffect::CopyForOtherOpponents`]). `could` is
/// what the copy could target, and nothing else is offered. A choice of anything else makes no
/// copy (see [CR 707.10c]): "If the player chooses to change some or all of the targets, the new
/// targets must be legal." So `you` may choose nothing where there is such a choice. An opponent
/// with one legal choice and no other isn't asked about.
///
/// "Other" leaves out the opponents whom the original targets, and those who control a permanent
/// it targets, or controlled it as it left the battlefield (see [CR 608.2h]): "the effect uses the
/// object’s last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
#[cold]
#[inline(never)]
fn one_for_each_other_opponent<L: Layout>(
    run: &mut Run<'_, '_, L>,
    you: Seat,
    original: &StackEntry<L>,
    could: &casting::TargetSet<L>,
) -> Result<(Bitboard<L::Slot>, PlayerSet), Stop> {
    let s = run.state();
    let mut others = s.opponents_of(you);
    for target in original.targets.as_slice() {
        let aimed = target.as_player().or_else(|| {
            let object = target.as_object()?;
            if s.is_current(object) {
                Some(s.controller(object.slot))
            } else {
                s.last_known(object).map(|row| row.derived.controller)
            }
        });
        if let Some(aimed) = aimed {
            others.remove(aimed);
        }
    }
    let (mut permanents, mut players) = (Bitboard::EMPTY, PlayerSet::NOBODY);
    let mut waiting = others;
    while let Some(opponent) = {
        let s = run.state();
        s.players_in_turn_order(waiting).next()
    } {
        waiting.remove(opponent);
        let s = run.state();
        let theirs = (s.in_zone(Zone::Battlefield)).filter(|slot| s.controller(slot) == opponent);
        let legal = theirs & could.objects;
        let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
        if legal != theirs || !could.players.contains(opponent) {
            options.push(Opt::Done)?;
        }
        if could.players.contains(opponent) {
            options.push(Opt::Player(opponent))?;
        }
        let shown = crate::engine::collapse(s, legal);
        Candidates::<L>::extend_options(&mut options, shown, |out, slot| {
            out.push(Opt::Object(slot))
        })?;
        let chosen = match *options.as_slice() {
            [] | [Opt::Done] => continue,
            [only] => only,
            [first, ..] => {
                let kind = if first == Opt::Done {
                    DecisionKind::ChooseUpTo
                } else {
                    DecisionKind::ChooseObject
                };
                let prompt = Prompt::new(Purpose::Choose).most(1);
                let options = options.as_slice().iter().copied();
                let (game, resolution) = run.resolving();
                choices::option(
                    game,
                    resolution,
                    you,
                    kind,
                    options,
                    prompt,
                    Bitboard::EMPTY,
                )?
            }
        };
        if let Opt::Player(player) = chosen {
            players.insert(player);
        } else if let Opt::Object(slot) = chosen {
            // One token of a stack is chosen, and only it is the copy's target.
            let (game, _) = run.resolving();
            let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
            permanents.insert(slot);
        }
    }
    Ok((permanents, players))
}

/// Puts one of `copies` of the spell on the stack for each permanent of `left` and each of
/// `players`, all of whose targets are that one, in the order the copies' controller chooses.
///
/// The extra copies that replacement effects add ([`extra_spell_copies`]) are aimed at nothing the
/// effect names: each has the original's targets unless its controller chooses new ones. The
/// player says where one goes in the order by choosing what the original targets, where that is one
/// permanent or player that no other copy targets, and otherwise the extra copies go on last.
#[cold]
#[inline(never)]
fn put_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    copies: &Copies<L>,
    (mut entry, what, modes, shares): (StackEntry<L>, Copiable<L>, ModePicks, &Shares<L>),
    mut left: Bitboard<L::Slot>,
    mut players: PlayerSet,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut made = Bitboard::EMPTY;
    let mut extra = if entry.spell().is_some() && !(left.is_empty() && players.is_empty()) {
        extra_spell_copies(run.game(), copies.controller)?
    } else {
        0
    };
    let original = (extra > 0).then(|| entry.clone());
    let added = copies.of_count(1, true)?;
    // Past the cap a player asked for each would never finish, so permanents that are alike have
    // their copies made together.
    let apart = run.state().each_token(left).count() <= super::TARGETED_BATCH_CAP;
    while !left.is_empty() || !players.is_empty() {
        let aim = (original.as_ref())
            .filter(|_| extra > 0)
            .and_then(|original| sole_target(run.state(), original, left, players));
        let (mut offered, mut offered_players) = (left, players);
        match aim {
            Some(NextAim::Permanent(slot)) => offered.insert(slot),
            Some(NextAim::Player(player)) => offered_players.insert(player),
            None => {}
        }
        let next = super::order::next_target(
            run,
            copies.controller,
            offered,
            offered_players,
            aim.is_some(),
        )?;
        if let Some(original) = &original
            && aim == Some(next)
        {
            added.make(run, original, what, modes, shares, &mut made)?;
            extra -= 1;
            continue;
        }
        let next = match next {
            NextAim::Permanent(slot) => slot,
            NextAim::Player(player) => {
                players = players.without(player);
                for target in entry.targets.as_mut_slice() {
                    *target = Target::player(target.spec(), player);
                }
                copies.make_either(run, &entry, what, modes, shares, &mut made)?;
                continue;
            }
        };
        let mut together = if apart {
            Bitboard::single(next)
        } else {
            left.filter(|slot| crate::engine::interchangeable(run.state(), slot, next))
        };
        left &= !together;
        while let Some(becomes) = together.min(|slot| slot) {
            together.remove(becomes);
            let becomes = run.state().object_ref(becomes);
            for target in entry.targets.as_mut_slice() {
                *target = Target::object(target.spec(), becomes);
            }
            copies.make_either(run, &entry, what, modes, shares, &mut made)?;
        }
    }
    if let Some(original) = &original {
        let last = copies.of_count(extra, true)?;
        last.make(run, original, what, modes, shares, &mut made)?;
    }
    Ok(made)
}

/// The one permanent or player that every target of `original` is, unless a copy for one of `left`
/// or `players` targets it too.
fn sole_target<L: Layout>(
    s: &State<L>,
    original: &StackEntry<L>,
    left: Bitboard<L::Slot>,
    players: PlayerSet,
) -> Option<NextAim<L>> {
    let (first, rest) = original.targets.as_slice().split_first()?;
    if let Some(player) = first.as_player() {
        let same = rest.iter().all(|target| target.as_player() == Some(player));
        return (same && !players.contains(player)).then_some(NextAim::Player(player));
    }
    let object = first.as_object()?;
    let same = rest.iter().all(|target| target.as_object() == Some(object));
    let there = s.is_current(object) && s.object(object.slot).zone() == Zone::Battlefield;
    (same && there && !left.contains(object.slot)).then_some(NextAim::Permanent(object.slot))
}

/// The permanents and players that `original`, the spell at a place on the stack, and `copy`, a
/// copy of it with its modes, could each target, but for what the original does target.
#[cold]
#[inline(never)]
fn every_other<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (original, place): (&StackEntry<L>, usize),
    (copy, modes, itself): (&StackEntry<L>, ModePicks, casting::Itself<L>),
) -> casting::TargetSet<L> {
    let changing = casting::Itself::changing(original, place);
    let picks = s.entry_modes(original);
    let could = every_target(s, t, (original, original), picks, changing);
    let may = every_target(s, t, (original, copy), modes, itself);
    let aimed = |player| {
        (original.targets.as_slice().iter()).any(|target| target.as_player() == Some(player))
    };
    casting::TargetSet {
        objects: could.objects & may.objects,
        players: (could.players).filter(|player| may.players.contains(player) && !aimed(player)),
        abilities: 0,
    }
}

/// What `original` targets, if it is still there, where the caster copies it for each other permanent
/// of `to`, or it is copied for every other permanent and player ([`instruction`]), and nothing
/// for any other copy. A target in a stack of like tokens is the token that keeps the stack's slot
/// as the others are split off.
fn targeted_already<L: Layout>(
    s: &State<L>,
    original: &StackEntry<L>,
    to: AimedAt,
    by: CopiedBy,
) -> Bitboard<L::Slot> {
    let others = match to {
        AimedAt::EveryOther => true,
        AimedAt::Permanents(to) => by == CopiedBy::Caster && !matches!(to, Objects::Other(_)),
        AimedAt::Paid(_) | AimedAt::OtherOpponents => false,
    };
    if !others {
        return Bitboard::EMPTY;
    }
    (original.targets.as_slice().iter())
        .filter_map(|target| target.as_object())
        .filter(|&object| s.is_current(object))
        .map(|object| object.slot)
        .collect()
}

/// Whether the object in `slot` is a legal choice for each target of the spell `entry`, whose
/// modes are `modes`, in place of the one it has. `itself` says what the entry is: one on the
/// stack, or a copy not yet there. `original` is the spell that `entry` copies, or `entry` itself
/// where it is no copy, which says what each target was chosen for ([`declaration`]).
fn legal_as_every_target<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (original, entry): (&StackEntry<L>, &StackEntry<L>),
    modes: ModePicks,
    itself: casting::Itself<L>,
    slot: L::Slot,
) -> bool {
    (0..entry.targets.len()).all(|i| {
        choices_at(s, t, (original, entry), modes, itself, i)
            .is_some_and(|set| set.objects.contains(slot))
    })
}

/// The legal choices for the target of `entry` at place `i` in place of the one it has, as
/// [`legal_as_every_target`] asks. None for a target with no [`declaration`].
fn choices_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (original, entry): (&StackEntry<L>, &StackEntry<L>),
    modes: ModePicks,
    itself: casting::Itself<L>,
    i: usize,
) -> Option<casting::TargetSet<L>> {
    let spec = declaration(s, t, original, modes, entry.targets.as_slice()[i].spec())?;
    let place = TargetPlace::new(i);
    Some(casting::new_targets(s, t, entry, spec, place, itself, i))
}

/// What the spell or ability `original`, whose modes are `modes`, says of the target that `spec`
/// numbers: in its own ability, or in the text of a card spliced onto it, whose targets follow
/// its own. The spell itself remembers those cards, so a copy that is not yet on the stack can't
/// be asked. None for a spliced card's target once the spell has left the stack.
fn declaration<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    original: &StackEntry<L>,
    modes: ModePicks,
    spec: SpecIx,
) -> Option<&'static TargetSpec> {
    let own = match original.ability_in(t)?.targets_or_modes() {
        Ok(specs) => specs.get(spec.index()),
        Err(modal) => {
            (modal.target(modes, spec)).and_then(|(mode, local)| mode.targets.get(local.index()))
        }
    };
    own.or_else(|| {
        // Another spell may be in the slot of one that has left.
        let on_stack = t.can(Capability::Splice) && s.spell(original.spell()?).is_some();
        on_stack
            .then(|| casting::splice::target_spec(s, t, original, spec))
            .flatten()
    })
}

/// The objects and players that are each a legal choice for every target of `entry`, which has
/// some ([`legal_as_every_target`]).
#[cold]
#[inline(never)]
fn every_target<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (original, entry): (&StackEntry<L>, &StackEntry<L>),
    modes: ModePicks,
    itself: casting::Itself<L>,
) -> casting::TargetSet<L> {
    let nothing = casting::TargetSet {
        objects: Bitboard::EMPTY,
        players: PlayerSet::NOBODY,
        abilities: 0,
    };
    (0..entry.targets.len())
        .map(|i| choices_at(s, t, (original, entry), modes, itself, i).unwrap_or(nothing))
        .reduce(|all, set| casting::TargetSet {
            objects: all.objects & set.objects,
            players: all.players.filter(|player| set.players.contains(player)),
            abilities: 0,
        })
        .unwrap_or(nothing)
}

/// Whether the spell or ability `spells` names, on the stack or as it last was there (see CR 608.2h), has
/// targets and the object in `slot` could be each of them ([`vellum_card::Filter::CouldBeTargetedBy`]).
/// The spell itself is asked, with the characteristics it has: its copy may still be unable to
/// target the object, and [`instruction`] then makes none.
#[cold]
#[inline(never)]
pub(crate) fn could_target<L: Layout>(
    scene: &Scene<'_, L>,
    spells: Objects,
    slot: L::Slot,
) -> bool {
    let (s, t) = (scene.s, scene.t);
    if let Some(place) = place_of(scene, spells) {
        let entry = &s.stack()[place];
        let itself = casting::Itself::changing(entry, place);
        return !entry.targets.is_empty()
            && legal_as_every_target(s, t, (entry, entry), s.entry_modes(entry), itself, slot);
    }
    let info = scene.subject.info;
    let departed = (spells == Objects::TriggeredOn)
        .then(|| {
            if info.stack_entry().is_some() {
                s.departed_ability(info)
            } else {
                info.object.and_then(|spell| s.departed_spell(spell))
            }
        })
        .flatten();
    departed.is_some_and(|row| {
        let is_spell = row.entry.spell().is_some();
        let qualities = is_spell.then(|| rule_change::Qualities {
            colors: row.colors_and_gift.colors(),
            types: row.types,
            subtypes: row.copiable.subtypes(t),
        });
        let itself = casting::Itself::copy(is_spell, qualities)
            .naming_triggered_on(&row.entry)
            .choosing(casting::chosen_type::of_spell(s, t, row.entry.spell()));
        !row.entry.targets.is_empty()
            && legal_as_every_target(
                s,
                t,
                (&row.entry, &row.entry),
                row.announced.modes(),
                itself,
                slot,
            )
    })
}
