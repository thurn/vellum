//! Counter ([CR 701.6](https://yawgatog.com/resources/magic-rules/#R7016)).
//!
//! Implements: CR 701.6

use vellum_card::{
    Ability, Act, Filter, Objects, Players, Replacement, Span, Types, Words, prompt,
};

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::casting;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Entry, Event, EventKind, Reason, ReplacementKind};
use crate::state::{Count, ObjectRef, StackEntry, StackItem, State, Zone};
use crate::table::GameTable;
use crate::zone::Place;
use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::reference::{Library, Spell};
use vellum_kernel::stacks::TriggerBatch as _;

/// Counters a spell ([CR 701.6a](https://yawgatog.com/resources/magic-rules/#R7016a)):
/// "To counter a spell or ability means to cancel it, removing it from the stack. It
/// doesn't resolve and none of its effects occur. A countered spell is put into its
/// owner's graveyard." Or into `to`, where the effect that counters it says so, and a
/// replacement on the spell may still exile it instead. Returns whether it was countered: a
/// spell no longer on the stack is not, nor is one that can't be countered
/// ([`rule_change::cant_be_countered`]), which stays where it is.
pub fn counter<L: Layout>(
    game: &mut Game<'_, L>,
    spell: Spell<L>,
    to: Zone,
    by: Option<Spell<L>>,
) -> Result<bool, Full> {
    if game.state.current(spell).is_none()
        || rule_change::cant_be_countered(game.state, game.table, spell, by)
    {
        return Ok(false);
    }
    let spell = one_copy(game, spell)?;
    let Some(entry) = game.state.take_off_stack(game.table, game.sink, spell)? else {
        return Ok(false);
    };
    let reason = Reason::Counter;
    casting::leave_stack(game.state, game.table, game.sink, &entry, to, reason)?;
    Ok(true)
}

/// [`counter`], for an effect that puts the card onto the battlefield under `you`'s control
/// instead of into its owner's graveyard.
#[cold]
#[inline(never)]
fn counter_onto_battlefield<L: Layout>(
    game: &mut Game<'_, L>,
    spell: Spell<L>,
    you: Seat,
    by: Option<Spell<L>>,
) -> Result<bool, Full> {
    if game.state.current(spell).is_none()
        || rule_change::cant_be_countered(game.state, game.table, spell, by)
    {
        return Ok(false);
    }
    let spell = one_copy(game, spell)?;
    if game
        .state
        .take_off_stack(game.table, game.sink, spell)?
        .is_none()
    {
        return Ok(false);
    }
    let entry = Entry {
        controller: Some(you),
        ..Entry::default()
    };
    let cards = Bitboard::single(spell.slot());
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    // The spell did not become this permanent, so what the spell was a copy of ends (see CR 400.7).
    s.end_card_copy(spell);
    let (to, reason) = (Zone::Battlefield, Reason::Counter);
    event::move_batch_by(s, t, sink, you, cards, to, reason, entry)?;
    Ok(true)
}

/// `spell`, or one copy split from it where it stands for several copies of a spell.
#[inline]
pub(crate) fn one_copy<L: Layout>(
    game: &mut Game<'_, L>,
    spell: Spell<L>,
) -> Result<Spell<L>, Full> {
    if !L::Batch::SUPPORTED {
        return Ok(spell);
    }
    let slot =
        crate::objects::copy::peel_spell_copy(game.state, game.table, game.sink, spell.slot())?;
    let spell = game.state.spell(game.state.object_ref(slot));
    Ok(spell.expect("a spell on the stack"))
}

/// [`counter`] by the spell or ability that `run` carries out. If the spell was countered, that
/// spell's or ability's controller did it, which "whenever a spell or ability you control
/// counters a spell" ([`Act::CountersSpell`]) triggers on once for each spell (see [CR 603.2c]):
/// "An ability triggers only once each time its trigger event occurs." A game with no card that
/// listens for acts pays one test for each spell countered. A creature spell is counted too for
/// the player who cast it, in a game with a card that asks
/// ([`vellum_card::Tally::CreatureSpellCounteredByOpponent`]).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
pub(crate) fn counter_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spell: Spell<L>,
    to: Zone,
) -> Result<bool, Stop> {
    let you = run.you();
    let by = run
        .resolution()
        .entry
        .spell()
        .and_then(|own| run.state().spell(own));
    if (run.game().table.replaces_any()).replaces(ReplacementKind::Countering)
        && exiled_instead(run, spell, by)?
    {
        return Ok(false);
    }
    let game = run.game();
    let asked = (game.table).tally_place(Count::CreatureSpellsCounteredByOpponents, Span::ThisTurn);
    // Read before the spell leaves the stack, which ends what it was.
    let thwarted = if asked.is_some() {
        creature_spell_caster(game.state, game.table, spell, you)
    } else {
        None
    };
    let listens = game.table.listens_anywhere().hears(EventKind::Acted);
    let cast_by = (listens.then(|| spell_caster(game.state, spell))).flatten();
    let countered = if to == Zone::Battlefield {
        counter_onto_battlefield(game, spell, you, by)?
    } else {
        counter(game, spell, to, by)?
    };
    if countered && let Some(caster) = thwarted {
        let count = Count::CreatureSpellsCounteredByOpponents;
        game.state.count(game.table, count, caster)?;
    }
    if countered && listens {
        crate::stack::trigger::player_acted(game.state, game.table, you, Act::CountersSpell)?;
        if let Some(caster) = cast_by {
            let act = Act::HasCastSpellCountered;
            crate::stack::trigger::player_acted(game.state, game.table, caster, act)?;
        }
    }
    Ok(countered)
}

/// Whether `spell`, which the spell or ability that `run` carries out would counter, is exiled
/// instead, because its controller has a permanent that says so
/// ([`vellum_card::Rewrite::ExileAndMayPlayFree`]; see [CR 614.1a]): "Effects that use the word
/// 'instead' are replacement effects." A spell that can't be countered would not be, so it stays
/// where it is. The player may then play the card without paying its mana cost, before the rest of
/// what countered the spell is carried out ([`crate::casting::start::offer_play_free`]). Several
/// such permanents of the player's do the same, so one is applied. A copy of a spell leaves no card
/// to play (see CR 707.10a).
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
fn exiled_instead<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spell: Spell<L>,
    by: Option<Spell<L>>,
) -> Result<bool, Stop> {
    let you = run.you();
    let game = run.game();
    // An instruction carried out before may have changed who controls the permanent.
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    if s.current(spell).is_none() || rule_change::cant_be_countered(s, game.table, spell, by) {
        return Ok(false);
    }
    let pick = |slot, _: &Ability, r: &Replacement| {
        (*r == Replacement::COUNTERED_TO_EXILE && s.controller(slot) == you).then_some(())
    };
    let found =
        crate::replacement::replacements(s, game.table, ReplacementKind::Countering, pick).next();
    let Some((_, _, ability, ())) = found else {
        return Ok(false);
    };
    crate::coverage::hit(ability);
    let spell = one_copy(game, spell)?;
    let slot = Bitboard::single(spell.slot());
    super::exile::exile(game, you, slot)?;
    let exiled = run.now_exiled(slot)?.objects;
    if let Some(card) = run.state().each_token(exiled).sole()
        && run.state().card_behind(card).is_some()
    {
        let (game, resolution) = run.resolving();
        casting::start::offer_play_free(game, resolution, card, you)?;
    }
    Ok(true)
}

/// The player who cast `spell`. None for a copy of a spell, which was not cast (see CR 707.10),
/// though a copy of a card that was cast remembers that it was (see CR 707.12). A spell that
/// another player has taken was still cast by the player it was taken from.
#[cold]
#[inline(never)]
fn spell_caster<L: Layout>(s: &State<L>, spell: Spell<L>) -> Option<Seat> {
    s.current(spell)?;
    let slot = spell.slot();
    let cast = !s.object(slot).is_token() || s.was_cast(slot);
    let caster = (s.spell_taken_from(slot)).unwrap_or_else(|| s.controller(slot));
    cast.then_some(caster)
}

/// The player who cast `spell`, if it is a creature spell and `by`, who controls what is about to
/// counter it, is an opponent of theirs.
#[cold]
#[inline(never)]
fn creature_spell_caster<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: Spell<L>,
    by: Seat,
) -> Option<Seat> {
    spell_caster(s, spell).filter(|&caster| {
        s.opponents_of(caster).contains(by)
            && Filter::Types(Types::CREATURE).matches(s, t, spell.slot(), caster, &Words::NONE)
    })
}

/// Counters the activated or triggered ability at `place` on the stack (CR 701.6a). Its
/// source is untouched, and a delayed triggered ability countered this way does not wait
/// again: it left the list of delayed triggers as it triggered
/// (see [CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)): "A delayed triggered
/// ability will trigger only once—the next time its trigger event occurs—unless it has a
/// stated duration". Returns whether it was countered.
pub(crate) fn counter_ability<L: Layout>(
    game: &mut Game<'_, L>,
    place: usize,
) -> Result<bool, Full> {
    if L::Batch::SUPPORTED && game.state.decrement_stack_batch(place) {
        return Ok(true);
    }
    let countered = game.state.take_ability_off_stack(game.sink, place)?;
    Ok(countered.is_some())
}

/// The topmost entry on the stack among the spells `spells` and the abilities at the places
/// `abilities`: its place, and its spell if it is one.
fn topmost<L: Layout>(
    s: &State<L>,
    spells: Bitboard<L::Slot>,
    abilities: u64,
) -> Option<(usize, Option<ObjectRef<L>>)> {
    let named = |place: usize, entry: &StackEntry<L>| match entry.spell() {
        Some(spell) => spells.contains(spell.slot),
        None => place < 64 && abilities & (1 << place) != 0,
    };
    let stack = s.stack().iter().enumerate().rev();
    stack
        .filter(|&(place, entry)| named(place, entry))
        .map(|(place, entry)| (place, entry.spell()))
        .next()
}

/// [`Effect::Counter`](vellum_card::Effect::Counter): "Counter [spell or ability]" (CR 701.6a).
/// Of several, the topmost first. The outcome is the spells countered.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    into_instruction(run, objects, Zone::Graveyard)
}

/// [`Effect::CounterInto`](vellum_card::Effect::CounterInto): "Counter [spell]. If that spell
/// is countered this way, [put it into `zone`] instead of putting it into its owner's
/// graveyard" (see [CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c): "later text
/// on the card may modify the meaning of earlier text"). Of several, the topmost first. The
/// outcome is the spells countered.
pub(crate) fn into_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    zone: Zone,
) -> Result<Outcome<L>, Stop> {
    counter_each(run, objects, zone, Types::NONE)
}

/// [`StackEffect::CounterOntoBattlefield`](vellum_card::StackEffect): "Counter [spell]. If [a
/// spell of one of `types`] is countered this way, put that card onto the battlefield under your
/// control instead of into its owner's graveyard" (see [CR 608.2c]). The outcome is the spells
/// countered.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
#[cold]
#[inline(never)]
pub(crate) fn onto_battlefield_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    types: Types,
) -> Result<Outcome<L>, Stop> {
    counter_each(run, objects, Zone::Graveyard, types)
}

/// Counters what `objects` names, putting a countered card into `zone`, or onto the battlefield
/// where it is a card of one of the types `onto`.
fn counter_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    zone: Zone,
    onto: Types,
) -> Result<Outcome<L>, Stop> {
    let mut spells = run.scene().objects(objects);
    let mut abilities = run.scene().abilities(objects);
    run.remember(spells)?;
    let mut countered = Bitboard::EMPTY;
    let mut sources = Bitboard::EMPTY;
    let mut named = Bitboard::EMPTY;
    let mut origins = Vec::new();
    // The topmost first: an entry leaving moves the places of those above it, and none of
    // those still to counter is above it.
    while let Some((place, spell)) = topmost(run.state(), spells, abilities) {
        if let Some(spell) = spell {
            spells.remove(spell.slot);
            let spell = run
                .state()
                .spell(spell)
                .expect("a spell entry's object is on the stack");
            // Read before it leaves the stack. A copy of a spell has no card to put anywhere.
            let slot = spell.slot();
            let table = run.game().table;
            let enters = !onto.is_empty()
                && run.state().card_behind(slot).is_some()
                && run.state().types(table, slot).intersects(onto);
            let to = if enters { Zone::Battlefield } else { zone };
            if counter_by(run, spell, to)? {
                countered.insert(spell.slot());
            }
        } else {
            abilities &= !(1 << place);
            // "Spells and abilities can't be countered." keeps it where it is.
            let entry = &run.state().stack()[place];
            let (controller, source, item) = (entry.controller(), entry.source(), entry.item);
            let table = run.game().table;
            let was_countered = !rule_change::protects_abilities(run.state(), table, controller)
                && counter_ability(run.game(), place)?;
            origins.extend(source.map(|source| (source, item, was_countered)));
        }
    }
    // Once all of them have left, since a token that leaves its stack takes its other abilities out
    // of their entries, which moves the places of those above.
    for (source, item, was_countered) in origins {
        let Some(source) = run.state().current(source) else {
            continue;
        };
        // Read before anything else moves: a card elsewhere is no permanent.
        let slot = source.reference().slot;
        if run.state().object(slot).zone() != Zone::Battlefield {
            continue;
        }
        // One token of a stack of them had the ability: it alone is affected.
        let game = run.game();
        let one = match item {
            StackItem::Triggered { of, .. }
                if L::Batch::SUPPORTED && was_countered && game.state.multiplicity(slot) > 1 =>
            {
                game.state.split_token_without(game.sink, slot, of)?
            }
            StackItem::Triggered { .. } | StackItem::Activated { .. } | StackItem::Spell { .. } => {
                crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?
            }
        };
        named.insert(one);
        if was_countered {
            sources.insert(one);
        }
    }
    run.keep_counter_sources(sources, named);
    Ok(Outcome::acted_on(run.state(), countered))
}

/// [`StackEffect::CounterToLibraryEnd`](vellum_card::StackEffect): "Counter [spell]. If that
/// spell is countered this way, put that card on your choice of the top or bottom of its owner's
/// library instead" (see [CR 608.2c]). The card goes to the top, and is then put on the bottom
/// if you say so: the library is hidden, and nobody acts in between. A copy of a spell leaves no
/// card to ask about (see CR 707.10a). The outcome is the spells countered.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
#[cold]
#[inline(never)]
pub(crate) fn to_library_end_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let outcome = into_instruction(run, objects, Zone::Library)?;
    let you = run.you();
    let countered = outcome.objects;
    for &slot in run.in_game_order(countered)?.iter() {
        let (game, resolution) = run.resolving();
        let card = game.state.object_ref(slot);
        if game.state.card_in(card, Library).is_none() {
            continue;
        }
        let owner = game.state.object(slot).owner().unwrap_or(you);
        let ask =
            Prompt::new(Purpose::TopOrBottom).places(prompt::Place::Top, prompt::Place::Bottom);
        let top = choices::yes_no(game, resolution, you, ask, Bitboard::single(slot))?;
        if !top && let Some(card) = game.state.card_in(card, Library) {
            game.state.reorder_library(card, Place::Bottom)?;
        }
        game.sink.note(Event::TopOrBottom {
            player: owner,
            from_top: top.then_some(1),
        });
    }
    Ok(outcome)
}

/// [`StackEffect::CounterToLibraryBottom`](vellum_card::StackEffect): "Counter [spell]. If that
/// spell is countered this way, put it on the bottom of its owner's library instead" (see
/// [CR 608.2c]). The card goes to the top and then to the bottom, with the library hidden and
/// nobody acting in between. A spell that can't be countered stays, and a copy of a spell leaves
/// no card. The outcome is the spells countered.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
#[cold]
#[inline(never)]
pub(crate) fn to_library_bottom_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let outcome = into_instruction(run, objects, Zone::Library)?;
    let you = run.you();
    for &slot in run.in_game_order(outcome.objects)?.iter() {
        let game = run.game();
        let card = game.state.object_ref(slot);
        let owner = game.state.object(slot).owner().unwrap_or(you);
        if let Some(card) = game.state.card_in(card, Library) {
            game.state.reorder_library(card, Place::Bottom)?;
            game.sink.note(Event::TopOrBottom {
                player: owner,
                from_top: None,
            });
        }
    }
    Ok(outcome)
}

/// [`StackEffect::ExileOtherSpellsAndCounterAbilities`]: every spell but the resolving one is
/// exiled, so one that can't be countered leaves too, and then every ability on the stack is
/// countered, topmost first, unless "spells and abilities can't be countered" keeps it there. All
/// members of a batch of like abilities are countered.
///
/// [`StackEffect::ExileOtherSpellsAndCounterAbilities`]: vellum_card::StackEffect
#[cold]
#[inline(never)]
pub(crate) fn dismiss_instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<(), Full> {
    let mut spells = casting::spells(run.state());
    if let Some(own) = run.resolution().entry.spell() {
        spells.remove(own.slot);
    }
    let you = run.you();
    super::exile::exile(run.game(), you, spells)?;
    // An entry leaving moves only the places above it.
    for place in (0..run.state().stack().len()).rev() {
        let entry = &run.state().stack()[place];
        if entry.spell().is_some() {
            continue;
        }
        let (controller, members) = (entry.controller(), entry.batch.count());
        let table = run.game().table;
        if rule_change::protects_abilities(run.state(), table, controller) {
            continue;
        }
        for _ in 0..members {
            counter_ability(run.game(), place)?;
        }
    }
    Ok(())
}

/// One entry of the stack, and how many of the spells or abilities it stands for an instruction
/// counters.
pub(crate) struct Named<L: Layout> {
    pub(crate) place: usize,
    pub(crate) spell: Option<ObjectRef<L>>,
    pub(crate) controller: Seat,
    pub(crate) count: u64,
}

/// Counters each of `entries`, which are listed the topmost first: an entry leaving moves only the
/// places above it. Returns the spells countered, and how many spells and abilities were. What
/// can't be countered stays, and is not counted.
#[cold]
#[inline(never)]
pub(crate) fn each_named<L: Layout>(
    run: &mut Run<'_, '_, L>,
    entries: Vec<Named<L>>,
) -> Result<(Bitboard<L::Slot>, u64), Stop> {
    let (mut spells, mut countered) = (Bitboard::EMPTY, 0);
    for entry in entries {
        for _ in 0..entry.count {
            if let Some(spell) = entry.spell {
                let Some(spell) = run.state().spell(spell) else {
                    break;
                };
                if counter_by(run, spell, Zone::Graveyard)? {
                    spells.insert(spell.slot());
                    countered += 1;
                }
            } else {
                let table = run.game().table;
                if rule_change::protects_abilities(run.state(), table, entry.controller) {
                    break;
                }
                countered += u64::from(counter_ability(run.game(), entry.place)?);
            }
        }
    }
    Ok((spells, countered))
}

/// [`StackEffect::CounterOpposingEntries`](vellum_card::StackEffect::CounterOpposingEntries):
/// "Counter all spells your opponents control and all abilities your opponents control." The
/// entries are those on the stack as the instruction begins, so nothing put there meanwhile is
/// countered. The outcome is the spells countered, and its number counts the abilities too.
#[cold]
#[inline(never)]
pub(crate) fn opposing_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Stop> {
    let opponents = run.state().opponents_of(run.you());
    counter_entries(run, |entry| opponents.contains(entry.controller()))
}

/// [`StackEffect::CounterAbilities`](vellum_card::StackEffect::CounterAbilities): "Counter all
/// abilities these players control", activated and triggered, and no spells.
#[cold]
#[inline(never)]
pub(crate) fn abilities_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let players = run.scene().players(players);
    counter_entries(run, |entry| {
        entry.spell().is_none() && players.contains(entry.controller())
    })
}

/// Counters each entry on the stack that `which` accepts, topmost first.
fn counter_entries<L: Layout>(
    run: &mut Run<'_, '_, L>,
    which: impl Fn(&StackEntry<L>) -> bool,
) -> Result<Outcome<L>, Stop> {
    let entries = (run.state().stack().iter().enumerate().rev())
        .filter(|(_, entry)| which(entry))
        .map(|(place, entry)| Named {
            place,
            spell: entry.spell(),
            controller: entry.controller(),
            count: if L::Batch::SUPPORTED {
                entry.batch.count()
            } else {
                1
            },
        })
        .collect();
    let (spells, countered) = each_named(run, entries)?;
    let number = L::Count::try_from_u64(countered).ok_or(Full::here())?;
    Ok(Outcome::of_count(spells, number))
}
