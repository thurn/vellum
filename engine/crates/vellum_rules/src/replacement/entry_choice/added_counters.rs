//! The counters a permanent's controller, or the opponent it chooses, may have it enter with:
//! tribute's, and riot's and unleash's additional counter, with what declining that gives.
//!
//! Implements: none. These are the parent module's tribute, riot and unleash.

use super::{Tribute, own_choice};
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityIx, Keywords, Prompt, Purpose, Replaced, Rewrite};
use crate::continuous::{layers, rule_change};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, Sink};
use crate::replacement::{Move, answer, entering_values, selected_copy};
use crate::state::{AbilityMask, CounterKind, State};
use crate::table::{Capability, GameTable};
use vellum_card::ChosenKind;
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::query::Copiable;

/// Applies a [`Rewrite::Tribute`] replacement to `m`, a move onto the battlefield whose other
/// replacements have applied ([CR 702.104a]): "“Tribute N” means “As this creature enters,
/// choose an opponent. That player may put an additional N +1/+1 counters on it as it
/// enters.”" Its controller chooses the opponent, which asks nothing where there is only one
/// (see CR 102.2), and that opponent answers [`Purpose::Tribute`] through the record of answers
/// ([`answer`]). On a yes the counters join the permanent's other entering counters, and the permanent remembers that tribute was paid
/// ([CR 702.104b]): "This condition is true if the opponent chosen as a result of the tribute
/// ability didn't have the creature enter the battlefield with +1/+1 counters as specified by
/// the creature's tribute ability." A player with no opponent pays nothing. Out of line: only a
/// game with a card that chooses as it enters comes here.
///
/// [CR 702.104a]: https://yawgatog.com/resources/magic-rules/#R702104a
/// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
#[cold]
#[inline(never)]
pub(crate) fn tribute<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: Move<L>,
) -> Result<Move<L>, Full> {
    let Some(n) = own_choice(s, t, sink, &m, |rewrite| {
        if let Rewrite::Tribute(n) = rewrite {
            Some(n)
        } else {
            None
        }
    })?
    else {
        return Ok(m);
    };
    let player = crate::replacement::entering_player(s, m.slot, m.entry.controller);
    // Nobody can choose to put counters where none can be put (see CR 101.2), so tribute isn't paid.
    let entering = crate::replacement::Entering {
        entry: m.entry,
        copied: selected_copy(sink, m.slot),
        controller: player,
        compleated: None,
    };
    if rule_change::entering_cant_get_counters(s, t, m.slot, CounterKind::PlusOne, entering)? {
        return Ok(m);
    }
    let about = Bitboard::single(m.slot);
    let Some(choose) =
        crate::interpret::catalog::player_decision(s, player, ChosenKind::Opponent, about)?
    else {
        return Ok(m);
    };
    let chosen = choose.candidates.option(answer(s, sink, &choose)?);
    let ChosenValue::Player(opponent) = crate::interpret::catalog::player_value(chosen) else {
        unreachable!("an opponent chosen among the players offered")
    };
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    list.push(Opt::Yes)?;
    list.push(Opt::No)?;
    let prompt = Prompt::new(Purpose::Tribute).count(u16::from(n));
    let d = Decision::options(opponent, DecisionKind::YesNo, list, prompt).about(about);
    if d.candidates.option(answer(s, sink, &d)?) != Some(Opt::Yes) {
        return Ok(m);
    }
    let count = L::Count::try_from_u64(u64::from(n)).ok_or(Full::here())?;
    m.entry.enters_with(CounterKind::PlusOne, count)?;
    m.entry.tribute = Tribute::Paid {
        by: opponent,
        counters: count,
    };
    Ok(m)
}

/// The question whether the permanent in `slot` enters with an additional counter of `kind`,
/// asked of `player` about the entering permanent, with the counter kind's index in
/// [`CounterKind::ALL`] as its `most`: [`Purpose::Riot`] where declining gives the keywords
/// `otherwise`, and [`Purpose::EntryCounter`] where it gives nothing.
fn question<L: Layout>(
    player: crate::ids::Seat,
    slot: L::Slot,
    kind: CounterKind,
    otherwise: Keywords,
) -> Result<Decision<L>, Full> {
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    list.push(Opt::Yes)?;
    list.push(Opt::No)?;
    let index = CounterKind::ALL
        .iter()
        .position(|&k| k == kind)
        .unwrap_or(0);
    let purpose = if otherwise.is_empty() {
        Purpose::EntryCounter
    } else {
        Purpose::Riot
    };
    let prompt = Prompt::new(purpose).most(u16::try_from(index).unwrap_or(0));
    Ok(Decision::options(player, DecisionKind::YesNo, list, prompt).about(Bitboard::single(slot)))
}

/// How many choices of an additional counter one permanent may be asked as it enters before the
/// game continues in the `Large` state representation, whose lists grow.
const MOST_COUNTERS: usize = 4;

/// The choices of an additional counter the permanent `m` moves has as it enters
/// ([`Rewrite::MayAddCounter`]), each the kind of counter and the keywords it gains otherwise:
/// its own, and then those other permanents would grant it on the battlefield, as "Other
/// Spiders you control have riot." grants an entering Spider riot (see [CR 614.12]): "Some
/// replacement effects modify how a permanent enters the battlefield. ... To determine which
/// replacement effects apply and how they apply, check the characteristics of the permanent as
/// it would exist on the battlefield, taking into account ... continuous effects that already
/// exist and would apply to the permanent." The state as it would be with the object entered is
/// made only in a game with a card that grants such a choice.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn counter_choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (slot, entry): (L::Slot, Entry<L>),
    copied: Option<Copiable<L>>,
) -> Result<L::Queue<Option<(CounterKind, Keywords)>, MOST_COUNTERS>, Full> {
    let mut found: L::Queue<Option<(CounterKind, Keywords)>, MOST_COUNTERS> = Default::default();
    let choice = |a: &Ability| {
        let r = a.replacement()?;
        match (r.replaces, r.rewrite) {
            (Replaced::ThisEnters, Rewrite::MayAddCounter { kind, otherwise }) => {
                Some((kind, otherwise))
            }
            _ => None,
        }
    };
    let face = entering_values(s, t, slot, entry, copied).face(t);
    if face.abilities.iter().any(|a| choice(a).is_some()) {
        let lost = layers::lost_entering(s, t, slot, entry, face, copied)?;
        for (n, ability) in (0u8..).zip(face.abilities) {
            if let Some(own) = choice(ability)
                && !lost.contains(AbilityIx::new(n))
            {
                crate::coverage::hit(ability);
                found.push(Some(own))?;
            }
        }
    }
    if t.can(Capability::GrantsEntryChoice) {
        layers::entered(s, t, slot, entry, copied, |entered| {
            for (_, ability) in entered.granted_abilities(t, slot) {
                if let Some(granted) = choice(ability) {
                    crate::coverage::hit(ability);
                    found.push(Some(granted))?;
                }
            }
            Ok(())
        })??;
    }
    Ok(found)
}

/// The `n`th question [`adding_counter`] asks about the land in `slot`, entering as `entry` says
/// and as a copy of `copied` if it is one, asked before it moves. None once there are no more.
#[cold]
#[inline(never)]
pub(crate) fn counter_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    n: u8,
) -> Result<Option<Decision<L>>, Full> {
    let choices = counter_choices(s, t, (slot, entry), copied)?;
    let player = crate::replacement::entering_player(s, slot, entry.controller);
    (choices.iter().flatten().nth(n.into()))
        .map(|&(kind, otherwise)| question(player, slot, kind, otherwise))
        .transpose()
}

/// Applies the [`Rewrite::MayAddCounter`] replacements of `m`, a move onto the battlefield whose
/// other replacements have applied ([`counter_choices`]). Its controller answers a [`question`]
/// for each, through the record of answers ([`answer`]), because each instance of riot works
/// separately ([CR 702.136b]): "If a permanent has multiple instances of riot, each works
/// separately." On a yes, the counter joins any the permanent already enters with of that kind.
/// On a no, the permanent arrives with the keywords the replacement gives otherwise, haste for
/// riot (CR 702.136a: "If you don't, it gains haste."). Out of line: only a game with a card
/// that chooses as it enters comes here.
///
/// [CR 702.136b]: https://yawgatog.com/resources/magic-rules/#R702136b
#[cold]
#[inline(never)]
pub(crate) fn adding_counter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: Move<L>,
) -> Result<Move<L>, Full> {
    let copied = selected_copy(sink, m.slot);
    let choices = counter_choices(s, t, (m.slot, m.entry), copied)?;
    let player = crate::replacement::entering_player(s, m.slot, m.entry.controller);
    for &(kind, otherwise) in choices.iter().flatten() {
        let d = question(player, m.slot, kind, otherwise)?;
        if d.candidates.option(answer(s, sink, &d)?) == Some(Opt::Yes) {
            m.entry.enters_with(kind, L::Count::ONE)?;
        } else {
            m.entry.otherwise = m.entry.otherwise.union(otherwise);
        }
    }
    Ok(m)
}

/// Has the permanent that just arrived, whose controller declined an additional counter, gain
/// `keywords`, what its replacement gives otherwise, for as long as it stays on the
/// battlefield: an effect of its own card that a change of control does not end. Riot's haste
/// (see CR 702.136a) lasts indefinitely, as Burning-Tree Vandal's rulings say. Out of line:
/// only a permanent that declined riot's counter comes here.
#[cold]
#[inline(never)]
pub(crate) fn gain_otherwise<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: vellum_kernel::reference::Permanent<L>,
    keywords: Keywords,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let (card, _) = s.definition(slot).record(t);
    let one = s.permanents_in(Bitboard::single(slot));
    s.start_effect_on_set(
        card,
        one,
        &[vellum_kernel::effects::LayerChange::AddKeywords(keywords)],
        vellum_kernel::store::Duration::Indefinite,
    )
}
