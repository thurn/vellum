//! The untap step's choice of a card type, as "each player chooses artifact, creature, or land
//! during their untap step. That player can untap only permanents of the chosen type this step."
//! says ([`RuleKind::UntapsOneType`], see [CR 502.3]): "the active player determines which
//! permanents they control will untap." and "effects can keep one or more of a player’s permanents
//! from untapping."
//!
//! The active player is asked once for each permanent that says it ([`Pending::UntapOfType`]),
//! before anything untaps and before the questions about which permanents stay tapped
//! ([`super::untap_choice`], [`super::untap_limit`]). A permanent untaps only if it has every type
//! chosen. One with two of the types untaps for either. Which permanents say it is read before
//! anything untaps, so one that is itself untapped in this step still asks nothing. A player with
//! nothing that would untap is asked nothing. No player receives priority while it is asked (see
//! CR 502.4).
//!
//! Implements: none. Asks the choice of CR 502.3, which the `untap` module declares.
//!
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023

use vellum_card::{ChosenKind, Governed, Types};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::rule_changes::RuleKind;

use super::{untap_choice, untap_limit};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::continuous::{layers, rule_change};
use crate::decision::{Answers, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter;
use crate::fixed::Full;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Event, Sink};
use crate::scratch::Scratch;
use crate::state::{Pending, State};
use crate::table::GameTable;

/// Opens the first [`Pending::UntapOfType`] if a permanent has the active player choose a type and
/// they have a permanent that would untap. Returns whether it did, so the untap step waits for the
/// answer. Called only in a game with a [`RuleKind::UntapsOneType`] rule.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    // The types are asked of the permanents as they are now, once any have phased in.
    layers::refresh(s, t, sink)?;
    if asker(s, t, Bitboard::EMPTY).is_none() || untap_choice::untapping(s, t).is_empty() {
        return Ok(false);
    }
    s.ask(Pending::UntapOfType {
        asked: Bitboard::EMPTY,
        times: 0,
        types: Types::NONE,
    });
    Ok(true)
}

/// The first permanent, but those in `asked`, that has the active player choose a type, with the
/// types it offers.
fn asker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    asked: Bitboard<L::Slot>,
) -> Option<(L::Slot, &'static [Types])> {
    let active = s.turn().active();
    rule_change::makers(s, t, RuleKind::UntapsOneType).find_map(|(maker, id, you)| {
        let rule = t.rule(id);
        let Governed::UntapOnlyChosenType(types) = rule.what else {
            unreachable!("a rule change of the kind that has a player choose a type to untap");
        };
        (!asked.contains(maker) && filter::is_for(&rule.players, active, you))
            .then_some((maker, types))
    })
}

/// The question of [`Pending::UntapOfType`]: the active player chooses one of the card types that
/// the permanent asking offers. If that permanent left with the player who owned it while the
/// question was open (see CR 800.4a), nothing is left to choose, and the only candidate ends the
/// questions.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    asked: Bitboard<L::Slot>,
) -> Result<Decision<L>, Full> {
    let Some((maker, types)) = asker(s, t, asked) else {
        let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
        list.push(Opt::Done)?;
        let prompt = Prompt::new(Purpose::CardType);
        let kind = DecisionKind::ChooseObject;
        return Ok(Decision::options(s.turn().active(), kind, list, prompt));
    };
    catalog::decision_among(
        t,
        s.turn().active(),
        ChosenKind::CardType,
        Prompt::new(Purpose::CardType),
        Bitboard::single(maker),
        |n| types.contains(&CARD_TYPES[usize::from(n)].0),
    )
}

/// Answers [`Pending::UntapOfType`] with the card type numbered `picked`, which joins `types`, those
/// chosen for the permanents asked about before, or with none if the permanent that asked has left. Asks for the next such permanent, or goes on to
/// the untap step's other questions and the untaps.
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    (mut asked, mut times, mut types): (Bitboard<L::Slot>, u8, Types),
    picked: Option<L::Count>,
) -> Result<(), Full> {
    if let Some(picked) = picked {
        let n = picked.to_u8_saturating();
        types = types.union(CARD_TYPES[usize::from(n)].0);
        let player = s.turn().active();
        let value = ChosenValue::CardType(n);
        x.events.note(Event::ValueChosen { player, value });
        // Each of a stack of identical tokens asks its own question, up to one for each type it
        // offers: more answers than that name no other type.
        times += 1;
        if let Some((maker, offered)) = asker(s, t, asked)
            && u64::from(times) >= s.multiplicity(maker).min(offered.len() as u64)
        {
            asked.insert(maker);
            times = 0;
        }
    }
    if asker(s, t, asked).is_some() {
        s.ask(Pending::UntapOfType {
            asked,
            times,
            types,
        });
        return Ok(());
    }
    if !t.rules_of(RuleKind::MayStayTapped).is_empty() && untap_choice::ask(s, t, types) {
        return Ok(());
    }
    let kept = kept(s, types);
    if let Some(kept) = untap_limit::settle(s, t, &mut x.events, kept)? {
        untap_choice::finish(s, t, x, a, kept)?;
    }
    Ok(())
}

/// The active player's permanents that lack one of `types`, the types chosen this untap step, and
/// so stay tapped in it. None while no type was chosen.
#[inline]
pub(super) fn kept<L: Layout>(s: &State<L>, types: Types) -> Bitboard<L::Slot> {
    if types.is_empty() {
        return Bitboard::EMPTY;
    }
    lacking(s, types)
}

/// [`kept`] once a type was chosen.
#[cold]
#[inline(never)]
fn lacking<L: Layout>(s: &State<L>, types: Types) -> Bitboard<L::Slot> {
    let active = s.turn().active();
    (s.permanents_with_derived())
        .filter(|&(_, d)| d.controller == active && !d.types.contains(types))
        .map(|(slot, _)| slot)
        .collect()
}
