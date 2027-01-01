//! Whether a spell on the stack would destroy something if it resolved right now
//! ([`vellum_card::Condition::WouldDestroy`]).
//!
//! The spell's instructions are followed in order on a copy of the game that is then dropped, so
//! nothing reaches the game, its log or its triggers. This is no resolution of the spell: no
//! player is asked anything, nothing random happens and no hidden card is read. An instruction
//! that would need one of those is left out ([`vellum_card::Foreseen`]), and so is each later one
//! that reads its result. No trigger or state-based action follows on the copy, because what one
//! of them destroys is not destroyed by the spell.
//!
//! Implements: none. Follows a spell's instructions without resolving it.

use vellum_card::effect::Stop as Until;
use vellum_card::{
    Effect, Foreseen, Keywords, Objects, Players, Regeneration, ResultsRead, TurnEffect,
};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::casting::splice;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::follow_own;
use crate::interpret::run::Run;
use crate::layout::{Layout, Queue as _};
use crate::replacement;
use crate::replacement::event::Sink;
use crate::resolution::Resolution;
use crate::stack::resolve::legal_targets;
use crate::state::{EntryMask as _, StackEntry, TargetPlace, TargetPlaces, placed};

use super::{Outcome, Putter, Scene};

/// How many passes of a repeated process are followed. A process that has destroyed nothing by
/// then is taken to destroy nothing.
const MOST_PASSES: u32 = 32;

impl<L: Layout> Scene<'_, L> {
    /// Whether one of the spells `spell` would destroy one of `objects`, which are read for this
    /// ability's controller.
    #[cold]
    #[inline(never)]
    pub(super) fn would_destroy(&self, spell: Objects, objects: Objects) -> Result<bool, Full> {
        for slot in self.objects(spell).one_per_stack().sorted(|slot| slot) {
            if let Some(place) = self.s.spell_stack_position(slot)
                // What the walk carries out never resolved, so no test counts it as covered.
                && crate::coverage::without_recording(|| self.entry_would_destroy(place, objects))?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell on the stack, as its resolution does"
    )]
    fn entry_would_destroy(&self, place: usize, objects: Objects) -> Result<bool, Full> {
        let t = self.t;
        let entry: StackEntry<L> = self.s.stack()[place].clone();
        // A permanent spell only enters the battlefield. What it does then is indirect.
        if !t
            .def(entry.card())
            .face(entry.face())
            .is_instant_or_sorcery()
        {
            return Ok(false);
        }
        let Some(ability) = entry.ability_in(t) else {
            return Ok(false);
        };
        // See CR 608.2b: "If all its targets, for every instance of the word "target," are now
        // illegal, the spell or ability doesn't resolve."
        let legal = legal_targets(self.s, t, &entry, ability);
        if !entry.targets.is_empty()
            && legal.is_empty()
            && !ability.says_it_resolves_without_targets()
        {
            return Ok(false);
        }
        let spell = entry.spell();
        let mut copy = self.s.clone();
        let mut sink = sink_for(&entry, place);
        let mut resolution = Resolution::new(entry, ability, legal, None);
        let mut game = Game::new(&mut copy, t, &mut sink);
        let mut walk = Walk {
            reader: self,
            objects,
            place,
            unknown: Unknown::default(),
            destroys: false,
        };
        let followed = if spell.is_some_and(|spell| splice::has_spliced(game.state, t, spell.slot))
        {
            splice::resolve(&mut game, &mut resolution, &mut |game, resolution| {
                follow(game, resolution, &mut walk)
            })
        } else {
            follow(&mut game, &mut resolution, &mut walk)
        };
        match followed {
            Err(Stop::Full(full)) => Err(full),
            _ => Ok(walk.destroys),
        }
    }
}

/// Gives `walk` the instructions of one part of the spell.
fn follow<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
    walk: &mut Walk<'_, L>,
) -> Flow {
    follow_own(game, resolution, &mut |run, effect| {
        // Each part keeps results of its own.
        walk.unknown.before = false;
        walk.unknown.earlier = false;
        walk.unknown.x = false;
        walk.step(run, effect)
    })
}

/// A sink that hears what the spell `entry`, at `place` on the stack, does on the copy.
fn sink_for<L: Layout>(entry: &StackEntry<L>, place: usize) -> Sink<L> {
    let mut sink = Sink::off();
    sink.resolving_spell = entry.spell();
    sink.resolving_for = Some(entry.controller());
    sink.enter_resolution(|| place);
    sink
}

/// Which results are unknown because the instruction that made them was left out.
#[allow(clippy::struct_excessive_bools, reason = "each is a separate result")]
#[derive(Clone, Copy, Default)]
struct Unknown {
    /// What the instruction before did.
    before: bool,
    /// What any earlier one left.
    earlier: bool,
    /// X, once a payment has been left out.
    x: bool,
    /// How many cards are in each hand and library.
    unseen: bool,
}

struct Walk<'s, L: Layout> {
    /// What the ability that asks reads its expressions against.
    reader: &'s Scene<'s, L>,
    objects: Objects,
    place: usize,
    unknown: Unknown,
    /// The answer, once it is yes.
    destroys: bool,
}

impl<L: Layout> Walk<'_, L> {
    /// Follows one instruction. It stops with an error once the answer is known, or once the
    /// spell's instructions end.
    fn step(&mut self, run: &mut Run<'_, '_, L>, effect: &'static Effect) -> Flow {
        if matches!(
            effect,
            Effect::Turn(TurnEffect::EndTurn | TurnEffect::RestartGame { .. })
        ) {
            return Err(Stop::EndTurn);
        }
        let left_out =
            |effect: &Effect| matches!(effect.foresee(), Foreseen::Skipped | Foreseen::Destroys);
        let reads = ResultsRead::of_effect(effect);
        // Instructions that can all be carried out are carried out together, as they would be.
        if !effect.any(&left_out)
            && !reads.unseen
            && self.knows(reads)
            && self.carry_out(run, effect)?
        {
            return Ok(());
        }
        match effect.foresee() {
            Foreseen::Destroys if self.knows(reads) => self.destroy(run, effect),
            Foreseen::Branches => self.branch(run, effect),
            Foreseen::Destroys | Foreseen::CarriedOut | Foreseen::Skipped => {
                self.leave_out(effect);
                Ok(())
            }
        }
    }

    /// Whether everything in `reads` is known on the copy.
    fn knows(&self, reads: ResultsRead) -> bool {
        !(reads.hidden
            || reads.foresees
            || reads.before && self.unknown.before
            || reads.earlier && self.unknown.earlier
            || reads.x && self.unknown.x
            || reads.unseen && self.unknown.unseen)
    }

    /// Leaves `effect` out: what it would have done is unknown from here on.
    fn leave_out(&mut self, effect: &Effect) {
        self.unknown.before = true;
        self.unknown.earlier = true;
        self.unknown.unseen = true;
        self.unknown.x |= effect.any(&|effect| {
            matches!(
                effect,
                Effect::May { .. }
                    | Effect::Unless { .. }
                    | Effect::UnlessAny { .. }
                    | Effect::EachMayPay { .. }
                    | Effect::FirstToPay { .. }
                    | Effect::MayPay { .. }
                    | Effect::MayPayUpTo { .. }
                    | Effect::MayPayAnyTimes { .. }
                    | Effect::MayPayBoundedX { .. }
                    | Effect::MayPayAnyLife { .. }
                    | Effect::MayPayAnyCounters { .. }
                    | Effect::Choice(_)
                    | Effect::Keyword(_)
            )
        });
    }

    /// Carries `effect` out on the copy with the interpreter, and returns whether it did. One that
    /// comes to a question, as a replacement effect of the game can ask, or to a random result
    /// changes nothing.
    fn carry_out(
        &mut self,
        run: &mut Run<'_, '_, L>,
        effect: &'static Effect,
    ) -> Result<bool, Stop> {
        let (state, registers) = (run.state().clone(), run.registers.clone());
        if self.unknown.before {
            run.registers.outcome = unread();
        }
        run.game().sink.asking.begin(&[], true)?;
        let done = run.carry_out(effect);
        let asking = &mut run.game().sink.asking;
        let asked = asking.end().is_some();
        let (_, random) = asking.take_record();
        let asked = run.resolving().1.question.take().is_some() || asked;
        match done {
            Ok(()) if random.is_empty() => {
                self.unknown.before &= is_unread(&run.registers.outcome);
                if run.state().outcome().is_some() {
                    return Err(Stop::Pause);
                }
                return Ok(true);
            }
            Err(Stop::Full(full)) if !asked => return Err(full.into()),
            Err(stop @ (Stop::EndTurn | Stop::EndCombatPhase | Stop::RestartGame)) => {
                return Err(stop);
            }
            Ok(()) | Err(Stop::Pause | Stop::Full(_)) => {}
        }
        let sink = sink_for(&run.resolving().1.entry, self.place);
        let game = run.game();
        *game.state = state;
        *game.sink = sink;
        run.registers = registers;
        Ok(false)
    }

    /// Whether `effect` destroys one of the objects asked about. If not, it is carried out.
    fn destroy(&mut self, run: &mut Run<'_, '_, L>, effect: &'static Effect) -> Flow {
        let (named, regeneration) = effect.destroys().expect("an instruction that destroys");
        refresh(run)?;
        let named = run.permanents(named).slots();
        let theirs = self.asked_about(run);
        for slot in (named & theirs).one_per_stack().sorted(|slot| slot) {
            if !self.is_saved(run, slot, regeneration)? {
                self.destroys = true;
                return Err(Stop::Pause);
            }
        }
        if !self.carry_out(run, effect)? {
            self.leave_out(effect);
        }
        Ok(())
    }

    /// The objects asked about, as they are on the copy.
    fn asked_about(&self, run: &Run<'_, '_, L>) -> Bitboard<L::Slot> {
        let reader = self.reader;
        Scene {
            s: run.state(),
            t: reader.t,
            subject: reader.subject,
            costs: reader.costs,
            x: reader.x,
            targets: reader.targets,
            registers: reader.registers,
            words: reader.words,
            direct_words: reader.direct_words,
        }
        .objects(self.objects)
    }

    /// Whether the permanent in `slot` would survive a destruction (see [CR 702.12b]): "A permanent
    /// with indestructible can't be destroyed." The other effects are those that replace it.
    ///
    /// [CR 702.12b]: https://yawgatog.com/resources/magic-rules/#R70212b
    fn is_saved(
        &self,
        run: &Run<'_, '_, L>,
        slot: L::Slot,
        regeneration: Regeneration,
    ) -> Result<bool, Full> {
        let s = run.state();
        Ok(
            (s.derived(slot).keywords).contains(Keywords::INDESTRUCTIBLE)
                || replacement::saves_from_effect(s, self.reader.t, slot, regeneration)?,
        )
    }

    /// Follows the instructions that `effect` holds.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "`Effect::foresee` classifies every instruction"
    )]
    fn branch(&mut self, run: &mut Run<'_, '_, L>, effect: &'static Effect) -> Flow {
        match *effect {
            Effect::Sequence(effects) => {
                effects.iter().try_for_each(|effect| self.step(run, effect))
            }
            Effect::If {
                condition,
                then,
                otherwise,
            } => {
                if !self.knows(ResultsRead::of(|visit| condition.walk(visit))) {
                    self.leave_out(effect);
                    return Ok(());
                }
                refresh(run)?;
                let branch = if run.scene().try_holds(&condition)? {
                    Some(then)
                } else {
                    otherwise
                };
                if let Some(branch) = branch {
                    return self.step(run, branch);
                }
                run.registers.outcome = Outcome::NOTHING;
                self.unknown.before = false;
                Ok(())
            }
            Effect::ForEachPlayer {
                players,
                starting_with_you,
                effect: body,
            } => {
                if !self.knows(ResultsRead::of(|visit| players.walk(visit))) {
                    self.leave_out(effect);
                    return Ok(());
                }
                self.each_player(run, players, starting_with_you, body)
            }
            Effect::ForEachObject {
                objects,
                effect: body,
            } => {
                if !self.knows(ResultsRead::of(|visit| objects.walk(visit))) {
                    self.leave_out(effect);
                    return Ok(());
                }
                self.each_object(run, objects, body)
            }
            Effect::ForEachTarget { spec, effect: body } => {
                let legal = run.registers.legal.clone();
                let targets = run.resolution().entry.targets.clone();
                let of = |mine: bool| -> Vec<TargetPlace> {
                    placed(targets.as_slice())
                        .filter(|&(place, target)| {
                            (target.spec() == spec) == mine && legal.contains(place)
                        })
                        .map(|(place, _)| place)
                        .collect()
                };
                let others = of(false);
                for place in of(true) {
                    let mut only = TargetPlaces::default();
                    for &place in others.iter().chain([&place]) {
                        only.insert(place);
                    }
                    run.registers.legal = only;
                    self.step(run, body)?;
                }
                run.registers.legal = legal;
                Ok(())
            }
            Effect::OwnersPut(body) => {
                let outer = std::mem::replace(&mut run.registers.putter, Putter::Owners);
                self.step(run, body)?;
                run.registers.putter = outer;
                Ok(())
            }
            Effect::WithSavedCount(count, body) => {
                if !self.knows(ResultsRead::of(|visit| count.walk(visit))) {
                    self.leave_out(effect);
                    return Ok(());
                }
                refresh(run)?;
                let count = run.scene().value(*count)?;
                let outer = run.registers.saved_count.replace(count);
                self.step(run, body)?;
                run.registers.saved_count = outer;
                Ok(())
            }
            Effect::Repeat { body, stop, .. } => self.repeat(run, effect, body, stop),
            // A linked player's instruction is carried out whole or not at all.
            _ => {
                self.leave_out(effect);
                Ok(())
            }
        }
    }

    /// Follows `body` for each of `players`, each from what the instruction before did.
    fn each_player(
        &mut self,
        run: &mut Run<'_, '_, L>,
        players: Players,
        starting_with_you: bool,
        body: &'static Effect,
    ) -> Flow {
        refresh(run)?;
        let who: PlayerSet = run.scene().players(players);
        let first = run.first_of(starting_with_you);
        let turns: Vec<_> = (run.state())
            .players_in_turn_order_from(first, who)
            .collect();
        let outer = run.registers.that_player;
        self.turns(run, turns, body, |run, player| {
            run.registers.that_player = Some(player);
        })?;
        run.registers.that_player = outer;
        Ok(())
    }

    /// Follows `body` for each of `objects`, each from what the instruction before did.
    fn each_object(
        &mut self,
        run: &mut Run<'_, '_, L>,
        objects: Objects,
        body: &'static Effect,
    ) -> Flow {
        refresh(run)?;
        let turns: Vec<_> = run
            .scene()
            .objects(objects)
            .one_per_stack()
            .sorted(|slot| slot);
        let outer = run.registers.each;
        self.turns(run, turns, body, |run, slot| {
            run.registers.each = Some(slot);
        })?;
        run.registers.each = outer;
        Ok(())
    }

    /// Follows `body` once for each of `turns`, which `begin` makes the one it is done for. The
    /// outcome is every turn's together, and is unknown if any turn's is.
    fn turns<T>(
        &mut self,
        run: &mut Run<'_, '_, L>,
        turns: Vec<T>,
        body: &'static Effect,
        begin: impl Fn(&mut Run<'_, '_, L>, T),
    ) -> Flow {
        let (before, unknown) = (run.registers.outcome, self.unknown.before);
        let (mut together, mut any) = (Outcome::NOTHING, false);
        for turn in turns {
            begin(run, turn);
            run.registers.outcome = before;
            self.unknown.before = unknown;
            self.step(run, body)?;
            together = together.with(run.registers.outcome)?;
            any |= self.unknown.before;
        }
        run.registers.outcome = together;
        self.unknown.before = any;
        Ok(())
    }

    /// Follows the passes of [`Effect::Repeat`] that no player chooses.
    fn repeat(
        &mut self,
        run: &mut Run<'_, '_, L>,
        effect: &'static Effect,
        body: &'static Effect,
        stop: Until,
    ) -> Flow {
        if let Until::Times(times) = stop {
            if !self.knows(ResultsRead::of(|visit| times.walk(visit))) {
                self.leave_out(effect);
                return Ok(());
            }
            refresh(run)?;
            let times = run.scene().count_amount(*times)?;
            let passes = (0..times.min(MOST_PASSES)).collect();
            self.turns(run, passes, body, |_, _| {})?;
            if times > MOST_PASSES {
                self.leave_out(effect);
            }
            return Ok(());
        }
        for _ in 0..MOST_PASSES {
            self.step(run, body)?;
            // "You may repeat this process": only the first pass is certain.
            let Some(condition) = stop.condition() else {
                break;
            };
            if !self.knows(ResultsRead::of(|visit| condition.walk(visit))) {
                break;
            }
            refresh(run)?;
            if !run.scene().try_holds(condition)? {
                return Ok(());
            }
            if let Some(action) = stop.action() {
                self.step(run, action)?;
            }
        }
        self.leave_out(effect);
        Ok(())
    }
}

/// Brings the copy's continuous effects up to date with what the instructions before did, as each
/// instruction of a resolution does first.
fn refresh<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<(), Full> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)
}

/// An outcome that no instruction comes to. An instruction that has none of its own leaves the one
/// before as it is, so this one shows that what came before is still unknown.
fn unread<L: Layout>() -> Outcome<L> {
    Outcome {
        hidden: true,
        players: PlayerSet::EVERYONE,
        ..Outcome::NOTHING
    }
}

fn is_unread<L: Layout>(outcome: &Outcome<L>) -> bool {
    outcome.hidden && !outcome.did && !outcome.players.is_empty()
}
