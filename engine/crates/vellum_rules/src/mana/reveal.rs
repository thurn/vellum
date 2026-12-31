//! Mana abilities whose cost reveals any number of cards from a hand ([`reveal_mana`]), as
//! "{T}: Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each
//! card revealed this way." says. A payment reveals as few cards as it needs, and at priority the
//! player picks them.
//!
//! Implements: none. Pays and resolves the mana abilities that `mana::pay` implements.

use vellum_card::{Chosen, Prompt, Purpose};

use super::changes::{self, MatchingChanges, Product};
use super::production::add_fixed;
use super::remembered::Paying;
use super::resolved;
use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, ManaColor, ObjectAbility};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::answer;
use crate::replacement::event::{self, Sink};
use crate::state::{CastStep, Pending, State};
use crate::table::{Capability, GameTable, RevealMana, counted_removal, reveal_mana, tap_x_mana};
use vellum_kernel::reference::Permanent;

/// The cards in the hand of `player` that `ability` of their permanent in `slot` may reveal.
fn able<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    cards: &Chosen,
) -> Bitboard<L::Slot> {
    let words = s.ability_words(t, slot, ability);
    let action = CostAction::Reveal;
    crate::casting::parts::candidates_through(s, t, player, slot, action, cards, words)
}

/// How many cards an activation of `a` of the permanent in `slot` may reveal for `paying`, each
/// number an activation of its own: only 0 for an ability that reveals none. An activation that
/// reveals no card makes no mana, so none is planned. The card being cast has left its
/// caster's hand by the time mana abilities are activated (see CR 601.2a and see CR 601.2g).
#[inline]
pub(super) fn numbers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    paying: Paying<L>,
) -> std::ops::RangeInclusive<u8> {
    let Some(RevealMana { cards, .. }) = reveal_mana(a) else {
        return 0..=0;
    };
    let able = able(s, t, player, slot, ability, cards) & !paying.spared(s, player);
    1..=u8::try_from(able.one_per_stack().count()).unwrap_or(u8::MAX)
}

/// Reveals `n` cards for `ability`, `a`, of the permanent in `slot`, as part of a payment:
/// those every player knows already first, and then in the order of their definitions, never of
/// their slots, which would tell where a card was in the library.
pub(super) fn reveal_for_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    n: u8,
) {
    let Some(RevealMana { cards, .. }) = reveal_mana(a) else {
        return;
    };
    let able = able(s, t, player, slot, ability, cards);
    let mut order = s.hand_by_definition(player);
    order
        .as_mut_slice()
        .sort_by_key(|&card| !s.players().in_seat_order().all(|p| s.knows(p, card)));
    let picked = order.iter().filter(|&&card| able.contains(card));
    for &card in picked.take(n.into()) {
        s.reveal(sink, player, card);
    }
}

/// Asks which cards to reveal for `ability` of the permanent in `slot`, tapped by hand toward a
/// payment that needs at least `least` of them, and reveals them. Returns how many.
#[cold]
#[inline(never)]
pub(super) fn reveal_picked<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    least: u8,
) -> Result<u8, Full> {
    let Some(RevealMana { cards, each, .. }) = (s.abilities(t, slot))
        .find(|&(id, _)| id == ability)
        .and_then(|(_, a)| reveal_mana(a))
    else {
        return Ok(0);
    };
    let able = able(s, t, player, slot, ability, cards);
    let picked = pick::<L>(s, sink, player, able, each, least.into())?;
    for &card in picked.iter() {
        s.reveal(sink, player, card);
    }
    u8::try_from(picked.len()).map_err(|_| Full::here())
}

/// Activates `ability`, `printed`, of `permanent` at priority: its controller picks the cards to
/// reveal, any number of them and none if they like, taps the permanent and gets the mana. The
/// picks are asked for as the action runs ([`answer`]), and [`asks`] says that it does.
#[cold]
#[inline(never)]
pub(super) fn activate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    (ability, printed): (ObjectAbility, &'static Ability),
    reveals: RevealMana,
) -> Result<(), Full> {
    let permanent = crate::zones::tokens::stack::split_permanent(s, sink, permanent)?;
    let slot = permanent.slot();
    let player = super::shared::activator(s, t, slot, printed);
    let source = permanent.into();
    let able = able(s, t, player, slot, ability, reveals.cards);
    // In the order they were picked, which is the order they are shown in.
    let picked = pick::<L>(s, sink, player, able, reveals.each, 0)?;
    let changes = if t.can(Capability::ManaChanges) && s.has_mana_changes() {
        changes::matching(s, t, (player, slot))?
    } else {
        MatchingChanges::default()
    };
    for &card in picked.iter() {
        s.reveal(sink, player, card);
    }
    let watched = resolved::begin(s, t, player, slot, true)?;
    event::set_tapped(s, t, sink, permanent, true)?;
    super::production::pay_life_added(s, t, sink, player, permanent)?;
    crate::coverage::hit(printed);
    if picked.is_empty() {
        if let Some(watched) = watched {
            watched.finish(s, t, sink, source)?;
        }
        return crate::continuous::layers::refresh(s, t, sink);
    }
    let made = u64::from(reveals.each) * picked.len() as u64;
    let product = if changes.can_replace() {
        changes.choose(s, t, sink, (player, slot), (made, reveals.kind))?
    } else {
        Product {
            mana: None,
            multiplier: changes.multiplier,
            recolored: 0,
        }
    };
    let (kind, made) = product
        .mana
        .map_or((product.own_kinds(reveals.kind), made), |m| {
            (m.colors, m.amount)
        });
    let color = ManaColor::ALL[super::solver::lowest_kind(kind)];
    if let Some(watched) = watched {
        let total = made.checked_mul(product.multiplier.max(1));
        watched.begin_product(s, t, sink, source, total.ok_or(Full::here())?, 0)?;
    }
    // Replacing or multiplying the ability's mana leaves the restriction on it (see CR 106.6).
    let words = s.ability_words(t, slot, ability);
    let restricted = super::borrowed::restricted(s, t, (player, slot), printed, &words)?;
    add_fixed(
        s,
        t,
        sink,
        (source, player),
        &[(color, made)],
        restricted,
        words,
        true,
        (changes, product),
    )
}

/// The cards `player` picks among `able` one at a time, each worth `each` mana, until they end it
/// with at least `least` picked.
fn pick<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    able: Bitboard<L::Slot>,
    each: u8,
    least: usize,
) -> Result<L::Queue<L::Slot, OPTIONS>, Full> {
    let mut left = able;
    let mut picked = <L::Queue<L::Slot, OPTIONS>>::default();
    while !left.is_empty() {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        if picked.len() >= least {
            options.push(Opt::Done)?;
        }
        Candidates::<L>::extend_options(&mut options, collapse(s, left), |out, card| {
            out.push(Opt::Object(card))
        })?;
        let prompt = Prompt::new(Purpose::RevealForMana)
            .count(each.into())
            .most(u16::try_from(left.one_per_stack().count()).unwrap_or(u16::MAX));
        let d = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt);
        let Some(Opt::Object(card)) = d.candidates.option(answer(s, sink, &d)?) else {
            break;
        };
        left.remove(card);
        picked.push(card)?;
    }
    Ok(picked)
}

/// Whether the priority action `option`, or the payment of the raised price or the choice of
/// objects that `s` waits for, activates an ability that asks as it runs: which cards to reveal ([`activate`]),
/// which permanents to tap ([`super::tapped_x`]), how many
/// counters to remove ([`super::counted::ask`]), which colors to add, or whether to add one
/// ([`vellum_card::Term::asks_as_paid`]) or which color an instruction after the mana reads
/// ([`Ability::reads_color_of_mana`]), which player gets its mana
/// ([`Ability::is_for_chosen_player`]), whether a player pays to stop its mana
/// ([`Ability::mana_unless`]), or for its X ([`super::announced`]).
pub(crate) fn asks<L: Layout>(s: &State<L>, t: &GameTable, option: Option<Opt<L>>) -> bool {
    if super::announced::asks(s, t, option) {
        return true;
    }
    let (slot, ability) = match (s.pending(), option) {
        (
            &(Pending::ManaPrice { slot, ability, .. }
            | Pending::Outlet { slot, ability, .. }
            | Pending::ManaColor { slot, ability }),
            _,
        )
        | (_, Some(Opt::Activate { slot, ability })) => (slot, ability),
        (Pending::Casting(casting), _)
            if let CastStep::Outlet { slot, ability, .. } = casting.step =>
        {
            (slot, ability)
        }
        _ => return false,
    };
    s.abilities(t, slot).any(|(id, a)| {
        id == ability
            && (reveal_mana(a).is_some()
                || tap_x_mana(a).is_some()
                || counted_removal(a).is_some()
                || a.is_for_chosen_player()
                || a.reads_color_of_mana()
                || a.mana_unless().is_some()
                || a.product().iter().any(|term| term.asks_as_paid()))
    })
}
