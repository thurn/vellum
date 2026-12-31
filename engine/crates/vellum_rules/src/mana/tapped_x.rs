//! Mana abilities whose cost taps X permanents their controller picks ([`tap_x_mana`]), as "{T}, Pay
//! 2 life, Tap X untapped tokens you control: Add X mana in any combination of colors." says. X is
//! how many the player picks, so they are asked for them alone, never for the number apart.
//!
//! Implements: none. Offers and pays the mana abilities that `mana::pay` implements.

use vellum_card::{Chosen, Prompt, Purpose, Words};
use vellum_kernel::reference::Permanent;

use super::production::activate_product;
use super::toll;
use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, ObjectAbility};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::answer;
use crate::replacement::event::{self, Sink};
use crate::state::{ManaAction, ManaActionStart, State};
use crate::table::{GameTable, tap_x_mana};

/// The untapped permanents of `player` that `ability` of theirs in `slot` may tap. A creature that
/// came under their control this turn is one of them, since only {T} in the ability's own cost asks
/// for more (see CR 302.6). The source is not, unless `slot` stands for other tokens like it: its {T}
/// taps it.
fn able<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    let words = s.ability_words(t, slot, ability);
    let action = CostAction::Tap;
    let mut able =
        crate::casting::parts::candidates_through(s, t, player, slot, action, chosen, words);
    if s.multiplicity(slot) == 1 {
        able.remove(slot);
    }
    able
}

/// Whether `player` can pay what `ability`, `a`, of the permanent in `slot` takes where it taps X
/// permanents: they have its life, and a permanent to tap. With none X is 0, and the activation would
/// pay life for no mana, so it is not offered. True for any other ability.
#[inline]
pub(super) fn can_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
) -> bool {
    tap_x_mana(a).is_none_or(|chosen| {
        toll::can_pay(s, t, player, slot, a)
            && !able(s, t, player, slot, ability, chosen).is_empty()
    })
}

/// Activates `ability`, `printed`, of `permanent` at priority: its controller picks the permanents to
/// tap, and the ability adds as much mana as they picked. All of the cost is paid as one event, and
/// the picks are asked for before any of it ([`answer`]).
#[cold]
#[inline(never)]
pub(super) fn activate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    (ability, printed): (ObjectAbility, &'static Ability),
    chosen: &Chosen,
) -> Result<(), Full> {
    let slot = permanent.slot();
    debug_assert_eq!(
        s.multiplicity(slot),
        1,
        "its activation took it off its stack"
    );
    let player = super::shared::activator(s, t, slot, printed);
    let able = able(s, t, player, slot, ability, chosen);
    let picked = pick(s, sink, player, slot, able)?;
    let x = u8::try_from(picked.len()).map_err(|_| Full::here())?;
    event::as_one_event(s, t, sink, |s, sink| {
        for &one in picked.iter() {
            let one = crate::zones::tokens::stack::split_one(s, sink, one)?;
            if let Some(target) = s.permanent_at(one) {
                event::tap_together(s, t, sink, target)?;
                let source = s.object_ref(slot);
                crate::casting::parts::note_tapped_for_mana_ability(s, t, source, one)?;
            }
        }
        activate_product(s, t, sink, permanent, ability, printed, x)
    })
}

/// The permanents `player` picks among `able` one at a time until they end it, for the ability of
/// the one in `slot`. A slot that stands for several identical tokens is picked once for each.
fn pick<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    able: Bitboard<L::Slot>,
) -> Result<L::Queue<L::Slot, OPTIONS>, Full> {
    let mut left = able;
    let mut picked = <L::Queue<L::Slot, OPTIONS>>::default();
    // X is kept in a byte, as every announced X of a mana ability is.
    while !left.is_empty() && picked.len() < usize::from(u8::MAX) {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Done)?;
        Candidates::<L>::extend_options(&mut options, collapse(s, left), |out, one| {
            out.push(Opt::Object(one))
        })?;
        let prompt = Prompt::new(Purpose::TapCost)
            .most(u16::try_from(s.each_token(left).count()).unwrap_or(u16::MAX));
        let d = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt)
            .about(Bitboard::single(slot));
        let Some(Opt::Object(one)) = d.candidates.option(answer(s, sink, &d)?) else {
            break;
        };
        picked.push(one)?;
        let taken = picked.iter().filter(|&&other| other == one).count() as u64;
        if taken >= s.multiplicity(one) {
            left.remove(one);
        }
    }
    Ok(picked)
}

/// The part of a cost that `action` pays by tapping X permanents for mana while it asks which, with
/// the words it reads through, so that the prompt can name them.
#[cold]
#[inline(never)]
pub(crate) fn being_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    action: &ManaAction<L>,
) -> Option<(CostAction, &'static Chosen, Words)> {
    let (ManaActionStart::Priority(_, Opt::Activate { slot, ability })
    | ManaActionStart::Price(slot, ability, ..)) = action.start
    else {
        return None;
    };
    let (_, a) = s.abilities(t, slot).find(|&(id, _)| id == ability)?;
    let chosen = tap_x_mana(a)?;
    Some((CostAction::Tap, chosen, s.ability_words(t, slot, ability)))
}
