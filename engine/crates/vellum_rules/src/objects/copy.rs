//! Copying a spell ([CR 707.10]): "To copy a spell, activated ability, or triggered ability
//! means to put a copy of it onto the stack; a copy of a spell isn't cast and a copy of an
//! activated ability isn't activated."
//!
//! A copy of a spell is an object in a slot of the shared pool, which holds tokens and spell
//! copies, marked as a token: a copy of a permanent spell becomes a token as it resolves
//! (see [CR 608.3f]). A prepare spell uses the same pool representation, and is cast under
//! its own permission (see CR 723.3c). A copy made by this module takes the original's
//! copiable values with the copier's exception, and a stack entry with the original's face,
//! targets, X and casting options paid. No "when you cast" ability triggers and no count
//! of spells cast counts it. When it leaves the stack it goes where a spell's card would, and
//! the state-based check ends it there (see [CR 704.5e]): "If a copy of a spell is in a zone other
//! than the stack, it ceases to exist."
//!
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
//! [CR 608.3f]: https://yawgatog.com/resources/magic-rules/#R6083f
//! [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
//!
//! Implements: CR 700.2f, CR 700.2g, CR 707.10

use vellum_card::{Amount, CopyChange, ExceptIx, ModePicks, Objects, Players, Words};
use vellum_kernel::memos::Memo;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::additions::Addition;
use crate::bitboard::Bitboard;
use crate::card::{Ability, Prompt, Purpose, Stop};
use crate::casting;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{Seat, SlotId};
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::query::Copiable;
use crate::replacement::event::{self, Event, EventKind, MatchedEvent, Reason, Sink};
use crate::resolution::Resolution;
use crate::state::{
    AbilityTarget, DepartedSpell, ObjectRef, Shares, StackEntry, StackItem, State, Target,
    TargetPlace, Zone,
};
use crate::table::Capability;
use crate::table::GameTable;

mod countered;
mod order;
mod targeting;
pub(crate) use countered::instruction as countered_instruction;
pub(crate) use targeting::{CopiedBy, could_target, instruction as targeting_instruction};

/// Maximum number of individual retarget prompts offered during a large batched `CopySpell`
/// before remaining copies keep the original targets in one batched stack entry, preventing
/// `decisions_per_turn` overflow on huge Storm counts.
const TARGETED_BATCH_CAP: u64 = 64;

/// [`Effect::CopySpell`](vellum_card::Effect::CopySpell): "Copy [spells] [count] times[, except
/// ...]. You may choose new targets for the copies" (CR 707.10). Each spell still on the stack is
/// copied `count` times, those of several spells in an order the player chooses ([`order::make`]).
/// The ability's own spell that has left the stack, as a storm trigger's countered spell has, the
/// spell that made the ability trigger, and the ability it triggered on the activation of are
/// copied as they last existed there ([`State::departed_spell`], [`State::departed_ability`]),
/// since the ability exists independently of them (see [CR 113.7a]) and uses its last known
/// information (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's
/// last known information." The player `controller` names puts the copies on the stack, so controls
/// and owns them and chooses their new targets ([CR 707.10]): "A copy of a spell is owned by the
/// player under whose control it was put on the stack." That is the ability's controller but for
/// demonstrate's opponent (see CR 702.144a), and with no such player, as when no opponent was
/// chosen, nothing is copied. The outcome is the copies.
///
/// [`State::departed_spell`]: crate::state::State::departed_spell
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match of the objects copied"
)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
    count: Amount,
    except: Option<ExceptIx>,
    new_targets: bool,
    controller: Players,
) -> Result<Outcome<L>, Stop> {
    let controller = if controller == Players::You {
        run.resolution().entry.controller()
    } else if let Some(player) = run.chooser(controller) {
        player
    } else {
        return Ok(Outcome::NOTHING);
    };
    let count = run.scene().amount(count)?;
    let chosen = run.scene().objects(spells);
    let abilities = run.scene().abilities(spells);
    let table = run.game().table;
    let entry = &run.resolution().entry;
    // See CR 707.9b: the exception is one the ability's own face lists, and the copy takes it
    // after those of what it copies. Its color words read through the text changes of the
    // spell or ability making the copy (see CR 612.1), as they are now.
    let addition = except.map(|ix| Addition::listed(table, entry.card(), entry.face(), ix));
    // The starting loyalty X of casualty X's copy, which the trigger carries: the copy's X.
    let loyalty = addition
        .filter(|a| (a.changes(table)).contains(&CopyChange::StartingLoyaltyOfSacrificed))
        .map(|_| entry.info().map_or(L::Count::ZERO, |info| info.amount));
    let words = run.state().entry_words(entry);
    let departed = departed_original(run, spells);
    let copies = Copies {
        count,
        controller,
        addition,
        loyalty,
        words,
        new_targets,
    };
    let mut made = Bitboard::EMPTY;
    let mut several = Vec::new();
    let divides = table.can(Capability::DividesDamage);
    // The copies go on above the entries there now, whose places stay as they are.
    for place in 0..run.state().stack().len() {
        let original = run.state().stack()[place].clone();
        if place < 64 && abilities & (1 << place) != 0 {
            // "This ability can't be copied": it was a legal target all the same.
            if !refuses_copies(table, &original) {
                let modes = run.state().entry_modes(&original);
                let shares = run.state().stack_shares(place);
                copies.make_ability(run, &original, modes, &shares)?;
            }
            continue;
        }
        let Some(slot) = (original.spell())
            .map(|spell| spell.slot)
            .filter(|&slot| chosen.contains(slot))
        else {
            continue;
        };
        // "This spell can't be copied", which is said of it on the stack alone.
        if refuses_copies(table, &original) {
            continue;
        }
        let what = run.state().copiable(slot);
        let modes = if table.can(Capability::ModalSpells) {
            run.state().spell_modes(slot)
        } else {
            ModePicks::default()
        };
        let shares = if divides {
            run.state().stack_shares(place)
        } else {
            Shares::default()
        };
        if chosen.sole().is_some() {
            copies.make(run, &original, what, modes, &shares, &mut made)?;
        } else {
            several.push(order::Original::new(original, what, modes, shares));
        }
    }
    order::make(run, &copies, several, &mut made)?;
    // CR 707.10: "A copy of a spell or ability copies both the characteristics of the spell
    // or ability and all decisions made for it". The resolving spell is still in the stack
    // zone, but resolution holds its entry and damage division until its instructions finish.
    let resolution = run.resolution();
    if let Some(spell) = resolution.entry.spell()
        && chosen.contains(spell.slot)
        && !refuses_copies(table, &resolution.entry)
    {
        let original = resolution.entry.clone();
        let shares = resolution.damage_shares.clone();
        let what = run.state().copiable(spell.slot);
        let modes = run.state().entry_modes(&original);
        copies.make(run, &original, what, modes, &shares, &mut made)?;
    }
    if let Some(row) = departed
        && !refuses_copies(table, &row.entry)
    {
        if row.entry.spell().is_none() {
            copies.make_ability(run, &row.entry, row.announced.modes(), &row.damage_shares)?;
            return Ok(Outcome::acted_on(run.state(), made));
        }
        copies.make(
            run,
            &row.entry,
            row.copiable,
            row.announced.modes(),
            &row.damage_shares,
            &mut made,
        )?;
    }
    Ok(Outcome::acted_on(run.state(), made))
}

/// Whether the spell or ability `entry` says that it can't be copied
/// ([`Ability::cant_be_copied`]).
fn refuses_copies<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    entry.ability_in(t).is_some_and(Ability::refuses_copies)
}

/// What `spells` names that has left the stack, as it last existed there, for an [`instruction`]
/// to copy: the ability's own spell, what it triggered on, or the spell it carries.
fn departed_original<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
) -> Option<DepartedSpell<L>> {
    let entry = &run.resolution().entry;
    match spells {
        Objects::This => (entry.source())
            .filter(|&source| run.state().spell(source).is_none())
            .and_then(|source| run.state().departed_spell(source))
            .cloned(),
        // "Whenever you cast a spell, copy it" and "when you next activate an exhaust ability,
        // copy it", of a spell or an ability that was countered in response.
        Objects::TriggeredOn => {
            let info = *entry.info()?;
            let state = run.state();
            (info.object.filter(|&spell| state.spell(spell).is_none()))
                .and_then(|spell| state.departed_spell(spell))
                .or_else(|| state.departed_ability(info))
                .cloned()
        }
        // The spell a reflexive ability carries from the trigger that made it.
        Objects::Carried => {
            let info = *entry.info()?;
            let state = run.state();
            (info.object.filter(|_| !info.carries_group()))
                .filter(|&spell| state.spell(spell).is_none())
                .and_then(|spell| state.departed_spell(spell))
                .cloned()
        }
        Objects::Target(_)
        | Objects::AttachedTo
        | Objects::Those
        | Objects::Each
        | Objects::LastOfThose
        | Objects::LookedAt
        | Objects::Sacrificed
        | Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::Tapped
        | Objects::Milled
        | Objects::Discarded
        | Objects::DiscardedBy(_)
        | Objects::ExiledThisWay
        | Objects::PutIntoGraveyardThisWay
        | Objects::TriggeredOnIn(_)
        | Objects::TriggeringSpellTarget
        | Objects::ThisIn(_)
        | Objects::Granter
        | Objects::Creator
        | Objects::AttachedToOf(_)
        | Objects::ExiledWithThis
        | Objects::ChosenPermanent
        | Objects::Pair
        | Objects::And(..)
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::Matching(..)
        | Objects::ExceptThose(_)
        | Objects::BlockedEarlierBy(_)
        | Objects::ExceptThoseOf(..)
        | Objects::PutOntoBattlefieldWithThis
        | Objects::Convoked
        | Objects::WasAttachedToThis(_)
        | Objects::RevealedBy(_)
        | Objects::DrawnThisTurn(_)
        | Objects::CarriedYouControl
        | Objects::All { .. }
        | Objects::InZoneOf { .. }
        | Objects::CardsIn { .. }
        | Objects::Everywhere(_)
        | Objects::Paid(_)
        | Objects::Other(_) => None,
    }
}

/// How an [`instruction`] makes the copies of each spell it copies.
struct Copies<L: Layout> {
    count: L::Count,
    controller: Seat,
    addition: Option<Addition<L::Card>>,
    /// The starting loyalty that the exception gives the copies, if it gives one.
    loyalty: Option<L::Count>,
    /// The text changes of the spell or ability making the copies, which the exception's
    /// words read through.
    words: Words,
    new_targets: bool,
}

impl<L: Layout> Copies<L> {
    /// CR 707.10: "A copy of a spell or ability copies both the characteristics of the spell
    /// or ability and all decisions made for it, including modes, targets, the value of X,
    /// and additional or alternative costs." An ability keeps its source and the information
    /// it triggered on. Putting the copy directly on the stack never triggers it again.
    fn make_ability(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        modes: ModePicks,
        shares: &Shares<L>,
    ) -> Result<(), Stop> {
        for _ in 0..self.count.to_u64() {
            let (game, resolution) = run.resolving();
            let mut copy = original.clone();
            match &mut copy.item {
                StackItem::Triggered { of, .. } => of.controller = self.controller.into(),
                StackItem::Activated { of, .. } => of.controller.hand_to_copier(self.controller),
                StackItem::Spell { .. } => return Ok(()),
            }
            // A copy of an ability is put on the stack, not activated, so no mana was spent on it.
            if game
                .table
                .can_either(Capability::MarksMana, Capability::ColorsSpent)
                && matches!(copy.item, StackItem::Activated { .. })
                && (copy.ability_in(game.table))
                    .is_some_and(vellum_card::Ability::reads_activation_mana)
            {
                copy.forget_activation_spent();
            }
            copy.batch = L::Batch::ONE;
            if self.new_targets && !copy.targets.is_empty() {
                retarget_copy(game, resolution, self.controller, &mut copy, modes, None, 0)?;
            }
            game.state
                .put_on_stack_with_words(game.sink, copy, Some(original.words))?;
            game.state.keep_stack_shares(shares.clone())?;
            if game.table.listens_anywhere().hears(EventKind::Targeted) {
                casting::top_targeted(game.state, game.table)?;
            }
        }
        Ok(())
    }

    /// Puts `count` copies of the spell whose entry is `original` and whose copiable values
    /// are `what` on the stack, noting each in `made`.
    fn make(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        mut what: Copiable<L>,
        modes: ModePicks,
        shares: &Shares<L>,
        made: &mut Bitboard<L::Slot>,
    ) -> Result<(), Stop> {
        let total = self.count.to_u64();
        if total == 0 {
            return Ok(());
        }
        if let Some(addition) = self.addition {
            what = what.with_addition_read(addition, run.game().table, &self.words)?;
        }
        let settled = (self.loyalty).map(|x| StackEntry {
            x,
            ..original.clone()
        });
        let original = settled.as_ref().unwrap_or(original);
        if !L::Batch::SUPPORTED || total == 1 || !run.game().table.batches() {
            for _ in 0..total {
                let (game, resolution) = run.resolving();
                let mut copy = original.clone();
                if self.new_targets {
                    choose_new_targets(game, resolution, self.controller, &mut copy, modes, what)?;
                }
                made.insert(put_copy(
                    game,
                    original.spell(),
                    self.controller,
                    what,
                    copy,
                    modes,
                    shares.clone(),
                    1,
                )?);
            }
            return Ok(());
        }
        if !self.new_targets || original.targets.is_empty() {
            let (game, _) = run.resolving();
            made.insert(put_copy(
                game,
                original.spell(),
                self.controller,
                what,
                original.clone(),
                modes,
                shares.clone(),
                total,
            )?);
            return Ok(());
        }
        if total <= TARGETED_BATCH_CAP {
            return self.make_targeted_small(run, original, what, modes, shares, made, total);
        }
        self.make_targeted_large(run, original, what, modes, shares, made, total)
    }

    /// Creates `total <= TARGETED_BATCH_CAP` targeted copies in `Large`, asking for each copy's
    /// targets individually while coalescing consecutive identical-target copies into one batch.
    #[allow(
        clippy::too_many_arguments,
        reason = "mirrors Copies::make parameters for the small-count targeted loop"
    )]
    fn make_targeted_small(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        what: Copiable<L>,
        modes: ModePicks,
        shares: &Shares<L>,
        made: &mut Bitboard<L::Slot>,
        total: u64,
    ) -> Result<(), Stop> {
        let mut last_slot: Option<L::Slot> = None;
        for _ in 0..total {
            let (game, resolution) = run.resolving();
            let mut copy = original.clone();
            choose_new_targets(game, resolution, self.controller, &mut copy, modes, what)?;
            if let Some(prev_slot) = last_slot
                && let Some(top) = game.state.stack().last()
                && top.spell().is_some_and(|r| r.slot == prev_slot)
                && top.targets.as_slice() == copy.targets.as_slice()
            {
                let next = top.batch.count().saturating_add(1);
                game.state.set_top_batch_count(next);
                // The copy joins the entry before it, but it was put on the stack all the same.
                if game.table.listens_anywhere().hears(EventKind::SpellCopied) {
                    copied(game.state, game.table, prev_slot, self.controller, 1)?;
                }
            } else {
                let slot = put_copy(
                    game,
                    original.spell(),
                    self.controller,
                    what,
                    copy,
                    modes,
                    shares.clone(),
                    1,
                )?;
                made.insert(slot);
                last_slot = Some(slot);
            }
        }
        Ok(())
    }

    /// Creates `total > TARGETED_BATCH_CAP` targeted copies in `Large`, peeling 1 copy each time
    /// the player chooses a new target (up to `TARGETED_BATCH_CAP`) and batching all remaining
    /// copies with the original targets into 1 stack entry.
    #[allow(
        clippy::too_many_arguments,
        reason = "mirrors Copies::make parameters for the large-count targeted loop"
    )]
    fn make_targeted_large(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        what: Copiable<L>,
        modes: ModePicks,
        shares: &Shares<L>,
        made: &mut Bitboard<L::Slot>,
        total: u64,
    ) -> Result<(), Stop> {
        let mut remaining = total;
        let mut peels: u64 = 0;
        while remaining > 0 {
            let (game, resolution) = run.resolving();
            let mut copy = original.clone();
            choose_new_targets(game, resolution, self.controller, &mut copy, modes, what)?;
            if copy.targets.as_slice() == original.targets.as_slice() {
                made.insert(put_copy(
                    game,
                    original.spell(),
                    self.controller,
                    what,
                    copy,
                    modes,
                    shares.clone(),
                    remaining,
                )?);
                break;
            }
            made.insert(put_copy(
                game,
                original.spell(),
                self.controller,
                what,
                copy,
                modes,
                shares.clone(),
                1,
            )?);
            remaining -= 1;
            peels += 1;
            if remaining > 0 && peels >= TARGETED_BATCH_CAP {
                let (game, _) = run.resolving();
                made.insert(put_copy(
                    game,
                    original.spell(),
                    self.controller,
                    what,
                    original.clone(),
                    modes,
                    shares.clone(),
                    remaining,
                )?);
                break;
            }
        }
        Ok(())
    }
}

/// Asks `controller` for each target of `copy` in the order they were chosen whether to keep it
/// or choose a new one, and sets each as it is answered
/// ([CR 707.10c](https://yawgatog.com/resources/magic-rules/#R70710c)): "The player may leave
/// any number of the targets unchanged, even if those targets would be illegal. If the player
/// chooses to change some or all of the targets, the new targets must be legal."
fn choose_new_targets<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    controller: Seat,
    copy: &mut StackEntry<L>,
    modes: ModePicks,
    what: Copiable<L>,
) -> Result<(), Stop> {
    let chosen = casting::chosen_type::of_spell(game.state, game.table, copy.spell());
    copy.item = StackItem::Spell {
        object: ObjectRef::default(),
        controller,
        card: copy.card(),
        face: copy.face(),
        costs: copy.costs(),
        paid: copy.paid(),
    };
    let qualities = crate::continuous::rule_change::asks_what_targets(game.table)
        .then(|| (what.colors(game.table), what.types(game.table)));
    retarget_copy(game, resolution, controller, copy, modes, qualities, chosen)
}

fn retarget_copy<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    controller: Seat,
    copy: &mut StackEntry<L>,
    modes: ModePicks,
    qualities: Option<(vellum_card::Colors, vellum_card::Types)>,
    chosen: u16,
) -> Result<(), Stop> {
    let Some(ability) = copy.ability_in(game.table) else {
        return Ok(());
    };
    for i in 0..copy.targets.len() {
        let place = TargetPlace::new(i);
        let target = copy.targets.as_slice()[i];
        let spec = target.spec();
        let declaration = if let Some(modal) = ability.modes() {
            let (mode, local) = modal.target(modes, spec).expect("a chosen mode's target");
            &mode.targets[local.index()]
        } else if let Some(declaration) = ability.targets().get(spec.index()) {
            declaration
        } else {
            // A target of a card spliced onto the original keeps its target: the copy has no
            // object yet to read the spliced cards from.
            continue;
        };
        let others = casting::new_targets(
            game.state,
            game.table,
            copy,
            declaration,
            place,
            casting::Itself::copy(copy.spell().is_some(), qualities)
                .naming_triggered_on(copy)
                .choosing(chosen),
            i,
        );
        let kept = (crate::stack::retarget::is_empty(&others)
            || casting::may_keep(game.state, game.table, copy, declaration, place))
        .then(|| option_of(target));
        let prompt = Prompt::new(Purpose::Retarget).most(1);
        let (earlier, _) = copy.targets.as_mut_slice().split_at_mut(i);
        let chosen = choose_target(
            game, resolution, controller, target, kept, others, prompt, earlier,
        )?;
        copy.targets.as_mut_slice()[i] = chosen;
    }
    Ok(())
}

/// Asks `controller` for a new target in place of `target`, one of `others` or, where it may
/// be kept, `kept`, the option that names it, with `prompt`, and returns the target chosen:
/// the step of a copy's "choose new targets" (see CR 707.10c) and of an effect that changes
/// the targets of a spell or ability on the stack (see CR 115.7). A batched ability or spell
/// copy chosen in the large layout is first peeled into an entry of its own, and the ability
/// places of `earlier`, targets chosen before it, are moved up past that entry.
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_target<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    controller: Seat,
    target: Target<L>,
    kept: Option<Opt<L>>,
    others: casting::TargetSet<L>,
    prompt: Prompt,
    earlier: &mut [Target<L>],
) -> Result<Target<L>, Stop> {
    let spec = target.spec();
    let chosen = choices::retarget(game, resolution, controller, kept, others, prompt)?;
    Ok(match chosen {
        Opt::Player(player) => Target::player(spec, player),
        Opt::Ability(place) => {
            let raw: usize = place.into();
            let peeled = game.state.peel_stack_entry(raw)?;
            if peeled != raw {
                for prev in earlier.iter_mut() {
                    if let Some(AbilityTarget::At(p)) = prev.as_ability()
                        && p >= peeled
                    {
                        *prev = Target::ability(prev.spec(), p + 1);
                    }
                }
            }
            Target::ability(spec, peeled)
        }
        Opt::Object(slot) if Some(chosen) != kept => {
            let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
            let slot = peel_spell_copy(game.state, game.table, game.sink, slot)?;
            let new = Target::object(spec, game.state.object_ref(slot));
            // A target chosen for an opponent is now chosen for this one's controller.
            match target.chosen_for() {
                Some(_) => new.for_opponent(game.state.controller(slot)),
                None => new,
            }
        }
        Opt::Object(_)
        | Opt::Pass
        | Opt::PlayLand(_)
        | Opt::PlayLandFace { .. }
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::ConvokeHybrid { .. }
        | Opt::FreeMulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Attack { .. }
        | Opt::AttackAll(_)
        | Opt::Defender(_)
        | Opt::AttackPlayer(_)
        | Opt::Block(_)
        | Opt::Lethal(_)
        | Opt::Cast { .. }
        | Opt::Activate { .. }
        | Opt::Mana { .. }
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::TurnFaceUp(_)
        | Opt::Unlock { .. }
        | Opt::PlotTop(_)
        | Opt::Lock { .. }
        | Opt::Companion => target,
    })
}

/// A target as the option that names it.
pub(crate) fn option_of<L: Layout>(target: Target<L>) -> Opt<L> {
    if let Some(r) = target.as_object() {
        return Opt::Object(r.slot);
    }
    if let Some(player) = target.as_player() {
        return Opt::Player(player);
    }
    match target.as_ability() {
        Some(AbilityTarget::At(place)) => Opt::Ability(crate::layout::index::<L>(place)),
        // An ability that has left the stack: an option no other target is.
        _ => Opt::Done,
    }
}

/// Peels 1 copy off a batched spell copy on the stack (`batch.count() > 1`) into a fresh pool
/// slot immediately above it, leaving `count - 1` copies batched. Returns the peeled slot, or
/// `slot` unchanged when it is not a batched spell copy.
pub(crate) fn peel_spell_copy<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<L::Slot, Full> {
    if !L::Batch::SUPPORTED || s.object(slot).zone() != Zone::Stack {
        return Ok(slot);
    }
    let Some(place) = s.spell_stack_position(slot) else {
        return Ok(slot);
    };
    if s.stack()[place].batch.count() <= 1 {
        return Ok(slot);
    }
    let controller = s.stack()[place].controller();
    let what = s.copiable(slot);
    let modes = if t.can(crate::table::Capability::ModalSpells) {
        s.spell_modes(slot)
    } else {
        ModePicks::default()
    };
    let shares = if t.can(crate::table::Capability::DividesDamage) {
        s.stack_shares(place)
    } else {
        Shares::default()
    };
    let new_slot = L::Slot::pool()
        .find(|&candidate| s.object(candidate).zone() == Zone::Nowhere)
        .ok_or(Full::here())?;
    let face = s.make_token(t, new_slot, controller, what)?;
    event::move_one(s, t, sink, new_slot, Zone::Stack, Reason::Effect)?;
    let spell = s
        .spell(s.object_ref(new_slot))
        .expect("a peeled spell copy just put on the stack");
    s.become_spell(spell, face, controller);
    if !modes.is_empty() {
        s.remember(new_slot, Memo::Modes(modes))?;
    }
    let kicked = casting::times_kicked(s, t, slot);
    if !kicked.is_zero() {
        s.remember(new_slot, Memo::Kicked(kicked))?;
    }
    if casting::splice::has_spliced(s, t, slot) {
        casting::splice::copy(s, slot, new_slot)?;
    }
    casting::gift::copy(s, t, slot, new_slot)?;
    let chosen = casting::chosen_type::of_spell(s, t, Some(s.object_ref(slot)));
    casting::chosen_type::copy(s, chosen, new_slot)?;
    let new_ref = s.object_ref(new_slot);
    s.peel_spell_stack_entry(place, new_ref, shares)?;
    Ok(new_slot)
}

/// Puts a copy (or a batch of `batch_count` identical copies in `Large`) with the copiable values
/// `what` and the entry `copy` (the original's, its targets chosen) on the stack under
/// `controller`'s control, in a free slot of the shared pool. Returns its slot. [`Full`] if the
/// pool or the stack has no room: the game then moves to the large layout, which has more of both.
/// `from` is the spell copied, whose choices made as it was cast (the times it was kicked, the
/// cards spliced onto it, the opponent promised its gift) the copy keeps. It is passed apart
/// from `copy`, whose object choosing new targets has already cleared.
#[allow(clippy::too_many_arguments)]
fn put_copy<L: Layout>(
    game: &mut Game<'_, L>,
    from: Option<ObjectRef<L>>,
    controller: Seat,
    what: Copiable<L>,
    mut copy: StackEntry<L>,
    modes: ModePicks,
    shares: Shares<L>,
    batch_count: u64,
) -> Result<L::Slot, Full> {
    let (s, t) = (&mut *game.state, game.table);
    let original = from.filter(|&original| s.is_current(original));
    // A spell that has left the stack is copied as it last was there (see CR 608.2h).
    let departed_gift = from
        .filter(|_| original.is_none())
        .and_then(|spell| s.departed_spell(spell))
        .and_then(|row| row.colors_and_gift.gift_to());
    let chosen = casting::chosen_type::of_spell(s, t, from);
    let kicked = original.map_or(L::Count::ZERO, |original| {
        casting::times_kicked(s, t, original.slot)
    });
    let slot = L::Slot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .ok_or(Full::here())?;
    let face = s.make_token(t, slot, controller, what)?;
    // It is put on the stack, not cast (CR 707.10): no Cast event follows.
    event::move_one(s, t, game.sink, slot, Zone::Stack, Reason::Effect)?;
    let spell = s
        .spell(s.object_ref(slot))
        .expect("a spell copy just put on the stack");
    s.become_spell(spell, face, controller);
    let (card, _) = s.definition(slot).record(t);
    copy.item = StackItem::Spell {
        object: s.object_ref(slot),
        controller,
        card,
        face,
        costs: copy.costs(),
        paid: copy.paid(),
    };
    if L::Batch::SUPPORTED {
        copy.batch = L::Batch::of(batch_count, false).expect("spell copy batch count >= 1");
    }
    // CR 700.2f: "Changing a spell or ability’s target can’t change its mode."
    // CR 700.2g: "A copy of a modal spell or ability copies the mode(s) chosen for it."
    if !modes.is_empty() {
        s.remember(slot, Memo::Modes(modes))?;
    }
    // The number of times the spell was kicked is a choice made for it (see CR 707.10).
    if !kicked.is_zero() {
        s.remember(slot, Memo::Kicked(kicked))?;
    }
    // So are the cards spliced onto it.
    if let Some(original) = original
        && casting::splice::has_spliced(s, t, original.slot)
    {
        casting::splice::copy(s, original.slot, slot)?;
    }
    // And the opponent promised its gift.
    if let Some(original) = original {
        casting::gift::copy(s, t, original.slot, slot)?;
    } else if let Some(opponent) = departed_gift {
        s.remember(slot, Memo::GiftTo(opponent))?;
    }
    // And the creature type chosen for its targets.
    casting::chosen_type::copy(s, chosen, slot)?;
    s.put_on_stack(game.sink, copy)?;
    // CR 707.10: "A copy of a spell or ability copies both the characteristics of the spell
    // or ability and all decisions made for it, including modes, targets, the value of X,
    // and additional or alternative costs."
    s.keep_stack_shares(shares)?;
    // See CR 707.10c: "the copy is put onto the stack with those targets."
    if t.listens_anywhere().hears(EventKind::Targeted) {
        casting::top_targeted(s, t)?;
    }
    if t.listens_anywhere().hears(EventKind::SpellCopied) {
        copied(s, t, slot, controller, batch_count)?;
    }
    Ok(slot)
}

/// Raises [`Event::SpellCopied`] for the copy in `slot` that `controller` just put on the
/// stack, for the abilities that trigger on a spell copied ("whenever you cast or copy"). In
/// `Large` the copy stands for `count` alike copies, each its own event, which match once as
/// [`MatchedEvent::Copied`] with `copies` set, so each ability queues one batch of `count`
/// triggers however large `count` is. Out of line: only a game with such an ability asks.
#[cold]
#[inline(never)]
fn copied<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    count: u64,
) -> Result<(), Full> {
    let copy = s.object_ref(slot);
    if count <= 1 {
        return crate::stack::trigger::match_event(s, t, &Event::SpellCopied { copy, controller });
    }
    let copies = L::Count::try_from_u64(count).ok_or_else(Full::here)?;
    crate::stack::trigger::match_built(
        s,
        t,
        &MatchedEvent::Copied {
            spell: copy,
            controller,
            cast: false,
            copies,
        },
    )
}
