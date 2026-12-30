//! Mana products that can ask for a choice as they resolve at priority.
//!
//! Implements: none. Resolves the products of the mana abilities that `mana::pay` implements.

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityIx, Amount, ChosenKind, CostAction, ManaColor, ObjectAbility, Prompt, Purpose,
};
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::objects::linked::exiled_colors;
use crate::replacement::answer;
use crate::replacement::event::{self, Sink};
use crate::state::{
    AbilityRef, CounterKind, ManaProduction, ManaType, ObjectRef, Pending, PendingTrigger, State,
    TriggeredAbility, Zone,
};
use crate::table::{Capability, GameTable, counted_removal, counted_term};
use vellum_card::{CostPart, Kinds};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::reference::Permanent;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::changes::{self, MatchingChanges};
use super::remembered;
use super::resolved;
use super::solver::lowest_kind;
use super::toll::Toll;
use crate::continuous::ability_cost::mana_life_added;

/// Pays the tap, any self-sacrifice, counter removal and life costs, then adds the product,
/// asking for its kinds (see [CR 605.3b]): "Rather, it resolves immediately after it is
/// activated." A cost that removes counters from the source may have no {T}
/// ([`crate::table::removed_counter`]). `x` is the X announced for it, 0 for a cost with none.
///
/// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
#[cold]
#[inline(never)]
#[allow(clippy::too_many_lines)]
pub(super) fn activate_product<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    x: u8,
) -> Result<(), Full> {
    let permanent = crate::zones::tokens::stack::split_permanent(s, sink, permanent)?;
    let slot = permanent.slot();
    let player = super::shared::activator(s, slot, printed);
    let source = permanent.into();
    let terms = printed.product();
    let (card, face) = s.definition(slot).record(t);
    // Effects that change what a source makes apply when it is tapped for mana.
    let tapped = printed.cost().does(CostAction::Tap);
    let changes = if t.can(Capability::ManaChanges) && s.has_mana_changes() {
        changes::of_cost(s, t, slot, tapped)?
    } else {
        MatchingChanges::default()
    };
    // How many counters to remove, where the cost leaves that to the player, is asked before
    // anything is paid (see CR 107.3a).
    let counted = match counted_removal(printed) {
        Some(kind) => Some((kind, super::counted::ask(s, sink, player, slot, kind, 0)?)),
        None => None,
    };
    let removed = counted.map(|(_, n)| n.to_u64());
    let watched = resolved::begin(s, t, player, slot, tapped)?;
    if tapped {
        event::set_tapped(s, t, sink, permanent, true)?;
    } else if printed.cost().untaps() {
        // {Q} (see CR 107.6).
        event::untap(s, t, sink, permanent)?;
    }
    if printed.cost().does(CostAction::Exert) {
        crate::combat::attack_choices::mark_exerted(s, t, slot, player)?;
    }
    remove_cost_counter(s, t, sink, source, crate::table::removed_counter(printed))?;
    super::raised::put_cost_counter(
        s,
        t,
        sink,
        source,
        player,
        crate::table::put_counter(printed),
    )?;
    if let Some((kind, n)) = counted {
        let game = &mut crate::game::Game::new(s, t, sink);
        crate::zones::counters::remove_from_object(game, source, kind, n)?;
    }
    let toll = Toll::of(s, t, slot, printed);
    pay_cost_toll(s, t, sink, player, toll)?;
    let words = s.ability_words(t, slot, ability);
    // Read before a sacrifice moves the source. Replacing or multiplying the ability's mana
    // leaves the restriction on it (see CR 106.6).
    let restricted = if printed.spend().is_some() {
        remembered::made_by(s, t, slot, printed, &words)?
    } else {
        None
    };
    let marks = remembered::marks_of(s, t, source);
    let linked_colors = if terms.iter().any(|term| {
        matches!(
            term.kinds,
            Kinds::ColorsOfExiledWithThis | Kinds::IfExiledWithThis(_)
        )
    }) {
        exiled_colors(s, t, source)
    } else {
        0
    };
    if printed.consumes_permanent() {
        if terms.iter().any(|term| {
            !matches!(term.amount, Amount::Fixed(_) | Amount::X)
                || matches!(term.kinds, Kinds::ColorsOfThis | Kinds::DeckColors)
        }) {
            s.record_last_known(permanent)?;
        }
        // See [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h):
        // "The player pays the total cost." The source leaves before the ability resolves.
        consume(s, t, sink, slot, printed)?;
    } else if printed.cost().parts().contains(&CostPart::RETURN_THIS) {
        if let Some(permanent) = s.permanent_at(slot) {
            remembered::keep_source(s, t, permanent)?;
        }
        s.record_last_known(permanent)?;
        event::move_one(s, t, sink, slot, Zone::Hand, event::Reason::Effect)?;
    }
    crate::coverage::hit(printed);
    if printed.is_effect_mana() {
        let index = match ability {
            ObjectAbility::Own(i) | ObjectAbility::Merged(_, i) => i,
            ObjectAbility::Granted(_) | ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => {
                AbilityIx::new(0)
            }
        };
        let activation = PendingTrigger {
            of: AbilityRef {
                source: Some(source),
                controller: player.into(),
                ability: TriggeredAbility::own(index),
                card,
                face,
            },
            ..PendingTrigger::default()
        };
        if let crate::card::Behavior::Data(effect) = printed.body() {
            crate::interpret::run_effect_mana(s, t, sink, activation, printed, words, effect)?;
        }
        return Ok(());
    }
    let mut fixed = [L::Mana::ZERO; 6];
    for (dst, &n) in fixed.iter_mut().zip(&changes.fixed) {
        *dst = L::Mana::try_from_u64(n).ok_or(Full::here())?;
    }
    let mut if_produced = [L::Mana::ZERO; 6];
    for (dst, &n) in if_produced.iter_mut().zip(&changes.if_produced) {
        *dst = L::Mana::try_from_u64(n).ok_or(Full::here())?;
    }
    let product = if changes.can_replace() {
        let numbers = (x, removed);
        let total = product_amount(s, t, source, player, (terms, numbers), words, linked_colors)?;
        changes.choose(s, t, sink, (player, slot), total)?
    } else {
        changes::Product {
            mana: None,
            multiplier: changes.multiplier,
        }
    };
    // How much it makes is known now, though its player may still have to choose the kinds.
    if let Some(watched) = watched {
        let (total, kinds) = if let Some(mana) = product.mana {
            (mana.amount, mana.colors)
        } else {
            let numbers = (x, removed);
            let total =
                product_amount(s, t, source, player, (terms, numbers), words, linked_colors)?;
            (total, certain_kinds(terms))
        };
        let total = total.checked_mul(product.multiplier).ok_or(Full::here())?;
        watched.begin_product(s, t, sink, source, total, kinds)?;
    }
    let (terms, produced) = if let Some(mana) = product.mana {
        add(
            s,
            sink,
            source,
            player,
            ManaColor::ALL[lowest_kind(mana.colors)],
            L::Mana::try_from_u64(
                mana.amount
                    .checked_mul(product.multiplier)
                    .ok_or(Full::here())?,
            )
            .ok_or(Full::here())?,
            (restricted, marks),
        )?;
        (&[][..], mana.colors)
    } else if printed.after_mana().is_empty()
        || (!printed.reads_color_of_mana()
            && (terms.iter()).any(|term| certain_kinds(std::slice::from_ref(term)) == 0))
    {
        // A term that leaves its kind to the player is asked for by `continue_product`, below the
        // instructions after the mana. They run first then, and none of them asks anything or reads
        // the color. "An activated mana ability doesn't go on the stack, so it can't be targeted,
        // countered, or otherwise responded to." (see CR 605.3b), so no player acts between the two.
        (terms, 0)
    } else {
        // Every term is a fixed number of one kind ([`Ability::mana_of_then`]), or of a kind chosen
        // here because an instruction after the mana reads it, so the mana is added whole before
        // those instructions.
        let mut produced = 0;
        for term in terms {
            let amount = term_amount(s, t, (source, player), term.amount, (x, removed), words)?;
            let amount = (amount.to_u64())
                .checked_mul(product.multiplier)
                .ok_or(Full::here())?;
            let kind = kind_of_term(s, t, sink, player, slot, term)?;
            let amount = L::Mana::try_from_u64(amount).ok_or(Full::here())?;
            add(s, sink, source, player, kind, amount, (restricted, marks))?;
            produced |= 1 << kind.index();
        }
        (&[][..], produced)
    };
    if !printed.after_mana().is_empty() {
        let index = match ability {
            ObjectAbility::Own(i) | ObjectAbility::Merged(_, i) => i,
            ObjectAbility::Granted(_) | ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => {
                AbilityIx::new(0)
            }
        };
        let activation = PendingTrigger {
            of: AbilityRef {
                source: Some(source),
                controller: player.into(),
                ability: TriggeredAbility::own(index),
                card,
                face,
            },
            ..PendingTrigger::default()
        };
        let made = (produced.is_power_of_two()).then(|| ManaColor::ALL[lowest_kind(produced)]);
        crate::interpret::after_mana(s, t, sink, activation, printed, made, Some(words))?;
    }
    continue_product(
        s,
        t,
        sink,
        source,
        player,
        ManaProduction {
            words,
            exiled_colors: linked_colors,
            terms,
            multiplier: L::Mana::try_from_u64(product.multiplier).ok_or(Full::here())?,
            fixed,
            type_produced: L::Mana::try_from_u64(changes.type_produced).ok_or(Full::here())?,
            if_produced,
            any_color: L::Mana::try_from_u64(changes.any_color).ok_or(Full::here())?,
            produced,
            tapped,
            restricted,
            marks,
            x,
        },
        removed,
    )
}

/// The kind of mana that `term` adds, of a mana ability of the permanent in `slot` that does more
/// than add mana: its one kind, or the one of its kinds that `player` chooses, through the record of
/// answers ([`answer`]). It is asked before the instructions after the mana, which may read the
/// color ([`vellum_card::Modification::ColorOfManaProduced`]).
fn kind_of_term<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    term: &vellum_card::Term,
) -> Result<ManaColor, Full> {
    let Kinds::Fixed(kinds) = term.kinds else {
        unreachable!("the kinds that the ability itself names")
    };
    if kinds.is_power_of_two() {
        return Ok(ManaColor::ALL[lowest_kind(kinds)]);
    }
    let d = crate::interpret::catalog::decision_among(
        t,
        player,
        ChosenKind::Color,
        Prompt::new(Purpose::ManaColor),
        Bitboard::single(slot),
        |n| kinds & (1 << n) != 0,
    )?;
    let choice = d.candidates.option(answer(s, sink, &d)?);
    let ChosenValue::Color(color) =
        crate::interpret::catalog::value::<L>(ChosenKind::Color, choice)
    else {
        unreachable!("a color among the colors offered")
    };
    Ok(ManaColor::ALL[lowest_kind(color.0)])
}

/// Adds the mana of `printed`, a mana ability of `source` that `player` activated with no {T} in
/// its cost and whose cost is paid, for a source that is no permanent and so has no marks: asks for
/// the kinds the ability leaves open. No effect adds to mana that no permanent was tapped for.
pub(super) fn add_untapped<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    player: Seat,
    printed: &'static Ability,
    words: vellum_card::Words,
) -> Result<(), Full> {
    let production = ManaProduction {
        words,
        exiled_colors: 0,
        terms: printed.product(),
        multiplier: L::Mana::ONE,
        fixed: [L::Mana::ZERO; 6],
        type_produced: L::Mana::ZERO,
        if_produced: [L::Mana::ZERO; 6],
        any_color: L::Mana::ZERO,
        produced: 0,
        tapped: false,
        restricted: None,
        marks: 0,
        x: 0,
    };
    continue_product(s, t, sink, source, player, production, None)
}

/// Moves the permanent in `slot` off the battlefield as the cost of its mana ability `printed`
/// ([`crate::table::is_consumed`]): sacrificed, or exiled for "Exile this artifact".
pub(super) fn consume<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    printed: &Ability,
) -> Result<(), Full> {
    if let Some(permanent) = s.permanent_at(slot) {
        remembered::keep_source(s, t, permanent)?;
    }
    if printed.exiles_permanent() {
        return event::move_one(s, t, sink, slot, Zone::Exile, event::Reason::Exile);
    }
    event::move_one(s, t, sink, slot, Zone::Graveyard, event::Reason::Sacrifice)
}

/// Removes the counters `removed` says, if any, from `source` as a mana ability's cost
/// ([`crate::table::removed_counter`]), all in one removal. It is paid before the ability adds
/// its mana (see CR 605.3b), and the ability was offered or planned only while the source had
/// that many.
pub(super) fn remove_cost_counter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    removed: Option<(vellum_card::CounterKind, u8)>,
) -> Result<(), Full> {
    let Some((kind, n)) = removed else {
        return Ok(());
    };
    debug_assert!(
        s.current(source)
            .is_some_and(|o| s.counters_of(o.reference().slot, kind) >= n.into()),
        "enough counters to remove"
    );
    crate::zones::counters::remove_from_object(
        &mut crate::game::Game::new(s, t, sink),
        source,
        kind,
        n.into(),
    )
}

/// Pays the life and energy that a mana ability's cost takes, if any, before the ability adds its
/// mana. It was offered or planned only while `player` had that much (see CR 119.4 and see CR 118.3).
pub(super) fn pay_cost_toll<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    toll: Toll,
) -> Result<(), Full> {
    if toll.is_none() {
        return Ok(());
    }
    if toll.energy != 0 {
        debug_assert!(
            super::toll::energy_of(s, t, player) >= toll.energy.into(),
            "energy to pay for a mana ability"
        );
        let count = L::Count::try_from_u64(toll.energy.into()).ok_or(Full::here())?;
        crate::casting::parts::pay_player_counter_count(
            s,
            t,
            sink,
            player,
            CounterKind::Energy,
            count,
        )?;
    }
    if toll.life == 0 {
        return Ok(());
    }
    let life = u8::try_from(toll.life).expect("a cost's life fits in a byte");
    debug_assert!(
        super::toll::life_pays(s, t, player, toll.life),
        "life to pay for a mana ability"
    );
    // A spell that is resolving meanwhile does not cause what its controller pays to activate this.
    let resolving_for = sink.resolving_for.take();
    let paid = crate::game::life::pay(
        &mut crate::game::Game::new(s, t, sink),
        player,
        L::Life::from(life),
    );
    sink.resolving_for = resolving_for;
    paid
}

/// Pays the life that a static ability adds to the cost of the mana ability being activated of
/// `permanent`, whose own cost takes none ([`mana_life_added`]).
#[inline]
pub(super) fn pay_life_added<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let life = mana_life_added(s, t, permanent.slot());
    if life == 0 {
        return Ok(());
    }
    let player = s.controller(permanent.slot());
    pay_cost_toll(s, t, sink, player, Toll::NONE.and_life(life.into()))
}

/// How much mana a term of `amount` makes, for a mana ability of `source` that `player` activated
/// with `x` as its X, or whose cost removed `removed` counters where its controller said how many.
#[inline]
fn term_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (source, player): (ObjectRef<L>, Seat),
    amount: Amount,
    (x, removed): (u8, Option<u64>),
    words: vellum_card::Words,
) -> Result<L::Mana, Full> {
    if let Amount::Fixed(n) = amount {
        Ok(L::Mana::from(n))
    } else if let Some(n) = removed {
        L::Mana::try_from_u64(counted_term(amount, n)).ok_or(Full::here())
    } else if let Amount::X = amount {
        Ok(L::Mana::from(x))
    } else {
        crate::interpret::mana_product_amount(s, t, source, player, amount, words)
    }
}

/// The kinds of mana that `terms` make without a choice.
fn certain_kinds(terms: &[vellum_card::Term]) -> u8 {
    let mut kinds = 0;
    for term in terms {
        if let Kinds::Fixed(bits) = term.kinds
            && bits.is_power_of_two()
        {
            kinds |= bits;
        }
    }
    kinds
}

fn product_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    player: Seat,
    (terms, numbers): (&[vellum_card::Term], (u8, Option<u64>)),
    words: vellum_card::Words,
    linked_colors: u8,
) -> Result<u64, Full> {
    let mut total = 0u64;
    for term in terms {
        if term.kinds == Kinds::DevotionColor {
            let most = super::devotion::most(s, t, source, player)?;
            total = total.saturating_add(most);
            continue;
        }
        let kinds = match term.kinds {
            Kinds::Fixed(bits) => bits,
            Kinds::DifferentColors => vellum_card::Colors::ALL.0,
            Kinds::CouldProduce(filter) => changes::could_produce(s, t, player, filter, &words),
            Kinds::ColorsCouldProduce(filter) => {
                changes::colors_could_produce(s, t, player, filter, &words)
            }
            Kinds::ColorsOfExiledWithThis => linked_colors,
            Kinds::ColorsOfThis => super::colors_of_source(s, t, source),
            Kinds::DeckColors => s.deck_colors_of(t, source).0,
            Kinds::IfExiledWithThis(color) => linked_colors & (1 << color.index()),
            Kinds::IfControlsColor(color) => {
                changes::colors_you_control(s, t, player, &words) & (1 << color.index())
            }
            Kinds::CommanderIdentity => s.commander_identity(t, player),
            Kinds::ColorsOfMatchingInGraveyard(filter) => {
                s.graveyard_colors(t, player, *filter, &words)
            }
            Kinds::ColorsAmong(filter) => changes::colors_among(s, t, player, filter, &words),
            Kinds::Chosen => s
                .is_current(source)
                .then(|| super::chosen_color(s, source.slot))
                .flatten()
                .map_or(0, |c| 1 << c.index()),
            Kinds::LastNoted => super::noted_types(s, source),
            Kinds::DevotionColor => unreachable!("counted above"),
        };
        if kinds != 0 {
            let amount = term_amount(s, t, (source, player), term.amount, numbers, words)?;
            total = total.saturating_add(amount.to_u64());
        }
    }
    Ok(total)
}

/// Adds the rest of `production`. `removed` is how many counters the ability's cost removed, where
/// its controller said how many: no term after one that asks for its kinds reads it
/// ([`counted_removal`]).
fn continue_product<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    player: Seat,
    mut production: ManaProduction<L>,
    removed: Option<u64>,
) -> Result<(), Full> {
    let words = production.words;
    while let Some((term, later)) = production.terms.split_first() {
        production.terms = later;
        if term.kinds == Kinds::DevotionColor {
            let kinds = super::devotion::colors(s, t, source, player)?;
            if kinds == 0 {
                continue;
            }
            // How much each answer adds is found once the color is named: 0 says so.
            s.ask(Pending::ManaType(ManaType {
                source,
                player,
                kinds,
                remaining: L::Mana::ONE,
                per_choice: L::Mana::ZERO,
                production: Some(production),
            }));
            return Ok(());
        }
        let numbers = (production.x, removed);
        let amount = term_amount(s, t, (source, player), term.amount, numbers, words)?;
        if amount.is_zero() {
            continue;
        }
        let kinds = match term.kinds {
            Kinds::Fixed(bits) => bits,
            // Those this ability has not made yet.
            Kinds::DifferentColors => vellum_card::Colors::ALL.0 & !production.produced,
            Kinds::CouldProduce(filter) => changes::could_produce(s, t, player, filter, &words),
            Kinds::ColorsCouldProduce(filter) => {
                changes::colors_could_produce(s, t, player, filter, &words)
            }
            Kinds::ColorsOfExiledWithThis => production.exiled_colors,
            Kinds::ColorsOfThis => super::colors_of_source(s, t, source),
            Kinds::DeckColors => s.deck_colors_of(t, source).0,
            Kinds::IfExiledWithThis(color) => production.exiled_colors & (1 << color.index()),
            Kinds::IfControlsColor(color) => {
                changes::colors_you_control(s, t, player, &words) & (1 << color.index())
            }
            Kinds::CommanderIdentity => s.commander_identity(t, player),
            Kinds::ColorsOfMatchingInGraveyard(filter) => {
                s.graveyard_colors(t, player, *filter, &words)
            }
            Kinds::ColorsAmong(filter) => changes::colors_among(s, t, player, filter, &words),
            Kinds::Chosen => s
                .is_current(source)
                .then(|| super::chosen_color(s, source.slot))
                .flatten()
                .map_or(0, |c| 1 << c.index()),
            Kinds::LastNoted => super::noted_types(s, source),
            Kinds::DevotionColor => unreachable!("asked above"),
        };
        if kinds == 0 {
            continue;
        }
        let scaled = amount
            .to_u64()
            .checked_mul(production.multiplier.to_u64())
            .ok_or(Full::here())?;
        let scaled = L::Mana::try_from_u64(scaled).ok_or(Full::here())?;
        if !kinds.is_power_of_two() {
            let (remaining, per_choice) = if term.kinds == Kinds::DifferentColors {
                // One color at a time, so that the next question leaves this one out.
                let left = amount.to_u64() - 1;
                if left != 0 {
                    let left = u8::try_from(left).map_err(|_| Full::here())?;
                    production.terms = vellum_card::Term::different_colors_left(left);
                }
                (L::Mana::ONE, production.multiplier)
            } else if term.uniform {
                (L::Mana::ONE, scaled)
            } else {
                (amount, production.multiplier)
            };
            s.ask(Pending::ManaType(ManaType {
                source,
                player,
                kinds,
                remaining,
                per_choice,
                production: Some(production),
            }));
            return Ok(());
        }
        add(
            s,
            sink,
            source,
            player,
            ManaColor::ALL[lowest_kind(kinds)],
            scaled,
            (production.restricted, production.marks),
        )?;
        production.produced |= kinds;
    }

    finish_product(s, t, sink, source, player, production)
}

fn finish_product<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    player: Seat,
    mut production: ManaProduction<L>,
) -> Result<(), Full> {
    let kinds = production.produced;
    // Both kinds of triggered additions and "is tapped for mana" triggers require the ability to
    // produce mana (see CR 106.12a).
    if kinds == 0 {
        return crate::continuous::layers::refresh(s, t, sink);
    }
    if production.tapped {
        production.tapped = false;
        if t.listens_anywhere()
            .hears(crate::replacement::event::EventKind::TappedForMana)
        {
            crate::stack::trigger::tapped_for_mana(s, t, source, player)?;
        }
        if resolved::heard(t) {
            resolved::additions_of_kinds(s, t, source, kinds)?;
        }
    }
    let mut extra = production.fixed.map(vellum_kernel::UnsignedNumber::to_u64);
    // "Whenever you tap a land for {C}": once, if the ability made any of that type.
    for (k, n) in production.if_produced.into_iter().enumerate() {
        if kinds & (1 << k) != 0 {
            extra[k] = extra[k].checked_add(n.to_u64()).ok_or(Full::here())?;
        }
    }
    changes::add_extra(s, sink, source, player, extra)?;
    production.fixed = [L::Mana::ZERO; 6];
    production.if_produced = [L::Mana::ZERO; 6];
    // What is left is mana other effects add.
    production.restricted = None;
    production.marks = 0;
    let remaining = production.type_produced;
    if !remaining.is_zero() {
        production.type_produced = L::Mana::ZERO;
        if kinds.is_power_of_two() {
            add(
                s,
                sink,
                source,
                player,
                ManaColor::ALL[lowest_kind(kinds)],
                remaining,
                (None, 0),
            )?;
        } else {
            let next = (!production.any_color.is_zero()).then_some(production);
            s.ask(Pending::ManaType(ManaType {
                source,
                player,
                kinds,
                remaining,
                per_choice: L::Mana::ONE,
                production: next,
            }));
            return Ok(());
        }
    }
    if !production.any_color.is_zero() {
        let remaining = production.any_color;
        s.ask(Pending::ManaType(ManaType {
            source,
            player,
            kinds: changes::ANY_COLOR_KINDS,
            remaining,
            per_choice: L::Mana::ONE,
            production: None,
        }));
        return Ok(());
    }
    crate::continuous::layers::refresh(s, t, sink)
}

/// Adds as much mana of each color as `made` says, restricted as `restricted` says, with what the
/// effects in `changes` make of a tap for it: the colors the activator of an outlet has chosen, or
/// the mana that cards revealed add ([`super::reveal`]).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn add_fixed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (source, player): (ObjectRef<L>, Seat),
    made: &[(ManaColor, u64)],
    restricted: Option<RememberedMana<L>>,
    words: vellum_card::Words,
    tapped: bool,
    (changes, product): (MatchingChanges<L::Slot>, changes::Product),
) -> Result<(), Full> {
    let mana = |n: u64| L::Mana::try_from_u64(n).ok_or(Full::here());
    let each = |all: [u64; 6]| -> Result<[L::Mana; 6], Full> {
        let mut out = [L::Mana::ZERO; 6];
        for (dst, n) in out.iter_mut().zip(all) {
            *dst = mana(n)?;
        }
        Ok(out)
    };
    // No matching effect leaves the multiplier of a default product at 0.
    let multiplier = product.multiplier.max(1);
    let marks = remembered::marks_of(s, t, source);
    let mut production = ManaProduction {
        words,
        exiled_colors: 0,
        terms: &[],
        multiplier: mana(multiplier)?,
        fixed: each(changes.fixed)?,
        type_produced: mana(changes.type_produced)?,
        if_produced: each(changes.if_produced)?,
        any_color: mana(changes.any_color)?,
        produced: 0,
        tapped,
        restricted,
        marks,
        x: 0,
    };
    for &(color, amount) in made {
        // An outlet may add as much as a mana value of 0, which is no mana of any color.
        if amount == 0 {
            continue;
        }
        let amount = mana(amount.checked_mul(multiplier).ok_or(Full::here())?)?;
        add(s, sink, source, player, color, amount, (restricted, marks))?;
        production.produced |= 1 << color.index();
    }
    finish_product(s, t, sink, source, player, production)
}

/// Adds the chosen kind and continues any remaining choices or terms of this activation.
pub(crate) fn choose_mana_type<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut choice: ManaType<L>,
    opt: Option<Opt<L>>,
) -> Result<(), Full> {
    let color = match opt {
        Some(Opt::Mana { color, .. }) => color,
        other => {
            let ChosenValue::Color(colors) =
                crate::interpret::catalog::value(ChosenKind::Color, other)
            else {
                unreachable!("a mana type among the offered types");
            };
            ManaColor::ALL[lowest_kind(colors.0)]
        }
    };
    let mut made = choice.per_choice;
    if let Some(production) = choice.production
        && made.is_zero()
    {
        let (source, player) = (choice.source, choice.player);
        let devotion = super::devotion::to_color(s, t, source, player, color)?;
        let scaled = devotion
            .checked_mul(production.multiplier.to_u64())
            .ok_or(Full::here())?;
        made = L::Mana::try_from_u64(scaled).ok_or(Full::here())?;
    }
    add(
        s,
        sink,
        choice.source,
        choice.player,
        color,
        made,
        (choice.production).map_or((None, 0), |p| (p.restricted, p.marks)),
    )?;
    if let Some(production) = &mut choice.production {
        production.produced |= 1 << color.index();
    }
    choice.remaining -= L::Mana::ONE;
    if !choice.remaining.is_zero() {
        s.ask(Pending::ManaType(choice));
    } else if let Some(production) = choice.production {
        return continue_product(s, t, sink, choice.source, choice.player, production, None);
    }
    Ok(())
}

/// Adds `amount` mana of `color`, each unit remembering what `restricted` says, if anything, or
/// marked with `marks` ([`remembered::marks_of`]).
fn add<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    (restricted, marks): (Option<RememberedMana<L>>, u8),
) -> Result<(), Full> {
    if let Some(mana) = restricted {
        let mana = RememberedMana { color, ..mana };
        return remembered::add_units(s, sink, source, player, mana, amount.to_u64());
    }
    let maker = source;
    let source = Some(source);
    let added = s.add_mana(player, source, color, amount)?;
    sink.note_from(source, added);
    if marks != 0 {
        s.mark_mana(player, color, marks, amount, maker)?;
    }
    Ok(())
}
