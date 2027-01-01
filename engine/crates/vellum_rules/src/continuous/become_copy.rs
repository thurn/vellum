//! Resolving instructions that change mana production or turn permanents into copies.
//!
//! Implements: none. Carries out continuous-effect instructions declared by the parent module.

use vellum_card::{ExceptIx, Objects};
use vellum_kernel::memos::Inherited;

use super::{bound, lasting, layers, start};
use crate::additions::Addition;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::state::{Continuous, Duration, Zone};
use crate::table::Capability;

#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana change of the resolving ability's printed face"
)]
pub(crate) fn change_mana_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    change: &'static vellum_card::ManaChange,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let controller = run.resolution().entry.controller();
    let duration = lasting(duration, controller);
    let chosen = match (change, run.chosen_value()) {
        (
            vellum_card::ManaChange::ChosenColorInstead { .. },
            Some(vellum_kernel::chosen::ChosenValue::Color(colors)),
        ) => colors,
        _ => vellum_card::Colors::NONE,
    };
    let (game, resolution) = run.resolving();
    let words = game.state.entry_words(&resolution.entry);
    let (card, face, ability) = resolution.text();
    let printed = game.table.def(card).face(face);
    let ability = match (resolution.entry.item, ability) {
        (_, Some(vellum_card::FaceAbility::Own(ix))) => ix,
        (crate::state::StackItem::Spell { .. }, _) => {
            let ix = printed
                .abilities
                .iter()
                .position(|a| a.kind() == vellum_card::AbilityKind::Spell)
                .expect("resolving spell has a spell ability");
            vellum_card::AbilityIx::new(u8::try_from(ix).expect("ability index fits u8"))
        }
        _ => unreachable!("ChangeMana needs its instruction on the card face"),
    };
    let vellum_card::Behavior::Data(root) = printed.abilities[ability.index()].body() else {
        unreachable!("ChangeMana comes from a data body");
    };
    let part = root
        .mana_change_part(change)
        .expect("resolving ChangeMana is in its ability's body");
    let effect = crate::state::ManaEffect {
        face,
        ability,
        part,
        controller,
        words: game.state.capture_ability_words(words)?,
        chosen,
    };
    if let vellum_card::ManaChange::ColorlessOf { permanents, .. } = *change {
        return change_mana_of(run, permanents, effect, duration);
    }
    let effect = Continuous::Mana(effect);
    start(game, resolution, effect, duration)?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// Starts the change to mana `effect` on each of `permanents` that is on the battlefield, as "if
/// target Plains is tapped for mana" says, each an effect of its own that ends as that permanent leaves
/// (see CR 611.2c).
#[cold]
#[inline(never)]
fn change_mana_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Objects,
    effect: crate::state::ManaEffect,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let mut left = run.permanents(permanents);
    let mut changed = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        changed.insert(permanent.slot());
        let (game, resolution) = run.resolving();
        start(
            game,
            resolution,
            Continuous::ManaOf(permanent, effect),
            duration,
        )?;
    }
    Ok(Outcome::acted_on(run.state(), changed))
}

/// [`Effect::BecomeCopy`](vellum_card::Effect::BecomeCopy): "[objects] become a copy of [of],
/// except ..." (see [CR 707.2]): "When copying an object, the copy acquires the copiable values of
/// the original object’s characteristics ... Other effects (including type-changing and
/// text-changing effects), status, counters, and stickers are not copied." A copy of an X/X
/// token takes the token's X, which sizes it ([`inherited`](crate::zones::tokens::inherited)).
/// What it copies is the first permanent `of` names, or a target an instruction before moved, as
/// it last was on the battlefield (see [CR 608.2h]), as "Exile target creature. Shards you control
/// become copies of it" does, or a card in exile or in a graveyard: a target, as "target creature
/// card exiled with it" and "target permanent card in your graveyard" name one, or one just chosen
/// ([`Objects::Those`]), as "you may choose a creature card from among them" does. Or it is the
/// spell the ability triggered on ([`triggering_spell`]), as "becomes a copy of that spell" says, or
/// the permanent it triggered on, as it last was if it has left (see CR 608.2h).
/// Or it is the card the ability triggered on as it was put into a graveyard
/// ([`Objects::TriggeredOnIn`]), as it last was there: no copy effect reached it there, so its
/// values are its card's wherever it has gone since.
/// Or it is the ability's own source, as it last was on the battlefield (see CR 608.2h).
/// With none of them, nothing happens. The exception at `except` of the resolving ability's face
/// goes after the values it copies
/// (see [CR 707.9b]), so a copy of the copy has it too. The outcome is the permanents that became
/// copies.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
pub(crate) fn become_copy_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    of: Objects,
    except: Option<ExceptIx>,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let table = run.game().table;
    let mut originals = run.permanents(of);
    let (mut values, own) = if let Some(original) = run.state().next_permanent(&mut originals) {
        (
            run.state().copiable_to_copy(original.slot()),
            run.state().inherited(table, original.slot()),
        )
    } else {
        let Some(found) = copied_off_battlefield(run, of)? else {
            return Ok(Outcome::NOTHING);
        };
        found
    };
    // A face-down original gives its blank values, never its hidden card (see CR 707.2).
    // What it was as it last was on the battlefield is read without the text of a graveyard's top
    // card, which is no copiable value.
    values = values.without_full_text(table).recorded(table);
    let named = bound::named_holder(run, duration);
    let by_tapped = matches!(duration, vellum_card::Duration::WhileTapped(_));
    if by_tapped && named.is_none() {
        return Ok(Outcome::NOTHING);
    }
    let duration = lasting(duration, run.resolution().entry.controller());
    let holder = if duration == Duration::WhileHolderAttached || by_tapped {
        named
    } else if duration.bound_to_source() {
        let (game, resolution) = run.resolving();
        let Some(source) = bound::bound_source(game, resolution, duration) else {
            return Ok(Outcome::NOTHING);
        };
        Some(source)
    } else {
        None
    };
    let kept = crate::zones::tokens::inherited(run.game().table, values, own);
    let entry = &run.resolution().entry;
    let source = entry.card();
    // Its color words read through the text changes of the spell or ability (see CR 612.1).
    let words = run.state().entry_words(entry);
    let face = entry.face();
    let exception = except.map(|ix| Addition::listed(run.game().table, source, face, ix));
    let mut copies = run.permanents(objects);
    // An attachment keeps only what it is attached to a copy (see CR 611.2b).
    if duration == Duration::WhileHolderAttached {
        copies = bound::hosts_of(run, holder, copies);
    }
    // Each target in `Objects::Target` names a single permanent, never a whole token stack.
    let one_per_target = matches!(objects, Objects::Target(_));
    let mut became = Bitboard::EMPTY;
    while let Some(mut copy) = run.state().next_permanent(&mut copies) {
        if one_per_target && run.state().has_stacks() && run.state().multiplicity(copy.slot()) > 1 {
            let game = run.game();
            let one = crate::zones::tokens::stack::split_one(game.state, game.sink, copy.slot())?;
            copy = game
                .state
                .permanent_at(one)
                .expect("split token is a permanent");
        }
        let game = run.game();
        // Each copy may keep a color of its own (see CR 707.9c).
        let values = if let Some(exception) = exception {
            let before = game.state.copiable_to_copy(copy.slot());
            values.with_addition_of(exception, game.table, &words, before)?
        } else {
            values
        };
        if let Some(holder) = holder {
            game.state
                .become_copy_bound(game.table, holder, source, copy, values, duration)?;
        } else {
            game.state
                .become_copy(game.table, source, copy, values, duration)?;
        }
        game.state.inherit(game.table, copy.slot(), kept)?;
        became.insert(copy.slot());
    }
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    if game.table.can(Capability::WorldRule) {
        crate::sba::world::note(game.state, game.table, game.sink)?;
    }
    Ok(Outcome::acted_on(run.state(), became))
}

type CopiedValues<L> = (crate::query::Copiable<L>, Inherited<L>);

/// Copiable values of `of` when it names no permanent on the battlefield: a moved target, what
/// the ability's cost took (see CR 608.2h, see CR 707.2), a card in exile/graveyard/library, or a
/// triggering object that has left.
#[cold]
#[inline(never)]
fn copied_off_battlefield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
) -> Result<Option<CopiedValues<L>>, Full> {
    let table = run.game().table;
    let of_object = |s: &crate::state::State<L>, slot: L::Slot| {
        (s.copiable_to_copy(slot), s.inherited(table, slot))
    };
    let scene = run.scene();
    if let Some(moved) =
        (scene.moved(of)).find_map(|known| known.copiable.map(|values| (values, known.inherited)))
    {
        return Ok(Some(moved));
    }
    // "It becomes a copy of this creature", once this creature has left the battlefield.
    if of == Objects::This {
        let source = run.resolution().entry.source();
        return Ok(source
            .and_then(|source| run.state().last_known(source))
            .filter(|row| row.was_permanent())
            .map(|row| (row.copiable, row.inherited)));
    }
    if matches!(of, Objects::Paid(_)) {
        let Some(paid) = scene.paid_object() else {
            return Ok(None);
        };
        return Ok(if let Some(row) = run.state().last_known(paid) {
            Some((row.copiable, row.inherited))
        } else {
            run.state()
                .current(paid)
                .map(|current| of_object(run.state(), current.reference().slot))
        });
    }
    if matches!(
        of,
        Objects::Target(_) | Objects::Those | Objects::LastOfThose | Objects::ExiledWithThis
    ) {
        let s = run.state();
        // A card revealed on top of a library is copied there (see CR 701.20a).
        let elsewhere =
            s.in_zone(Zone::Exile) | s.in_zone(Zone::Graveyard) | s.in_zone(Zone::Library);
        let cards = scene.objects(of) & elsewhere;
        let Some(&card) = run.in_game_order(cards)?.iter().next() else {
            return Ok(None);
        };
        return Ok(Some(of_object(run.state(), card)));
    }
    if matches!(of, Objects::TriggeredOnIn(Zone::Graveyard)) {
        let Some(card) = run.resolution().entry.info().and_then(|info| info.object) else {
            return Ok(None);
        };
        if run.state().object(card.slot).is_token() {
            return Ok(None);
        }
        return Ok(Some((
            run.state().copiable_of_card(card.slot),
            Inherited::NOTHING,
        )));
    }
    if matches!(of, Objects::TriggeredOn) {
        let left = (scene.departed_triggered_on_row())
            .filter(|row| row.was_permanent())
            .map(|row| (row.copiable, row.inherited));
        return Ok(left.or_else(|| Some((triggering_spell(run)?, Inherited::NOTHING))));
    }
    Ok(None)
}

/// The values a permanent takes that becomes a copy of the spell the resolving ability triggered
/// on, as "becomes a copy of that spell" says: the spell's copiable values, the blank ones of a
/// face-down spell among them (see CR 708.2), or those it had as it left the stack, as when it was
/// countered in response (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the
/// object's last known information." None if the ability triggered on no spell.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn triggering_spell<L: Layout>(run: &mut Run<'_, '_, L>) -> Option<crate::query::Copiable<L>> {
    let table = run.game().table;
    let object = run.resolution().entry.info()?.object?;
    let s = run.state();
    let values = match s.spell(object) {
        Some(spell) => s.copiable(spell.slot()),
        None => s.departed_spell(object)?.copiable,
    };
    Some(crate::zones::tokens::as_copied(table, values))
}
