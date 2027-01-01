//! Adding the mana that a mana ability's own definition names, as its instructions are followed. A
//! player chose the kind of mana as they activated it. A copy of one resolves from the stack, where
//! nobody activated it ([`crate::objects::copy`]), so there its player chooses as it resolves.
//!
//! Implements: CR 106.3

use vellum_card::{Amount, ChosenKind, Colors, Kinds, ManaSet, Players, Prompt, Purpose, Term};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::add::{add_by, add_restricted};
use super::{changes, devotion};
use crate::bitboard::Bitboard;
use crate::card::{ManaColor, Stop};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::ObjectRef;

/// [`ManaGain::Choice`](vellum_card::ManaGain::Choice): "[Player] adds [mana]" ([CR 106.3]): "A
/// spell or ability that produces mana instructs a player to add that mana", of the kind its
/// activator chose among those it produces. The outcome is the mana added.
///
/// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
pub(crate) fn add_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    mana: ManaSet,
) -> Result<Outcome<L>, Stop> {
    let activated = !run.resolution().from_stack;
    let chosen = run.resolution().mana;
    debug_assert!(!activated || mana.includes(chosen));
    let mut added = L::Count::ZERO;
    let count = L::Count::from(mana.amount);
    for player in run.in_turn_order(players) {
        let kind = if activated {
            chosen
        } else {
            choose(run, player, mana.colors, 1)?
        };
        add_kind(run, player, kind, count)?;
        added = added.checked_add(count).ok_or(Full::here())?;
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// [`ManaGain::Product`](vellum_card::ManaGain::Product): "[Player] adds [the mana ability's
/// terms]" (see CR 106.3), each term's amount as it is now. A term of one kind adds that kind.
/// A term of several kinds adds the kind its activator chose as they activated the ability,
/// which must be one of them: the payments that choose a kind for each unit apart plan with
/// the terms themselves. Of a copy on the stack, its player chooses now ([`add_choosing`]). The
/// outcome is the mana added.
pub(crate) fn add_product_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let resolution = run.resolution();
    let (source, chosen) = (resolution.entry.object(), resolution.mana);
    let activated = !resolution.from_stack;
    let terms = resolution.ability.product();
    let mut added = L::Count::ZERO;
    for term in terms {
        let kinds = if activated && term.kinds == Kinds::DevotionColor {
            1 << chosen.index()
        } else {
            kinds_of(run, source, term.kinds)?
        };
        if kinds == 0 {
            continue;
        }
        if !activated {
            let count = add_choosing(run, players, term, kinds)?;
            added = added.checked_add(count).ok_or(Full::here())?;
            continue;
        }
        let kind = if kinds.is_power_of_two() {
            ManaColor::ALL[kinds.trailing_zeros() as usize]
        } else {
            debug_assert!(kinds & (1 << chosen.index()) != 0);
            chosen
        };
        let count = amount_of(run, term, kind)?;
        for player in run.in_turn_order(players) {
            add_kind(run, player, kind, count)?;
            added = added.checked_add(count).ok_or(Full::here())?;
        }
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// The kinds of mana that a term of `kinds` may add now, a bit each in the order of
/// [`ManaColor::ALL`]: none where it adds nothing.
fn kinds_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    source: Option<ObjectRef<L>>,
    kinds: Kinds,
) -> Result<u8, Full> {
    let controller = run.resolution().entry.controller();
    let words = run.scene().words();
    let game = run.game();
    let (s, t) = (&*game.state, game.table);
    Ok(match kinds {
        Kinds::Fixed(bits) => bits,
        Kinds::CouldProduce(filter) => changes::could_produce(s, t, controller, filter, &words),
        Kinds::ColorsCouldProduce(filter) => {
            changes::colors_could_produce(s, t, controller, filter, &words)
        }
        Kinds::CommanderIdentity => s.commander_identity(t, controller),
        Kinds::ColorsNotedInDraft(card) => t.draft_notes(controller, card).colors.0,
        Kinds::ColorsOfExiledWithThis => source.map_or(0, |source| {
            crate::objects::linked::exiled_colors(s, t, source)
        }),
        Kinds::IfExiledWithThis(color) => source.map_or(0, |source| {
            crate::objects::linked::exiled_colors(s, t, source) & (1 << color.index())
        }),
        Kinds::ColorsOfThis => source.map_or(0, |source| super::colors_of_source(s, t, source)),
        // An outlet's, which adds them itself (`super::outlet`).
        Kinds::PaidCouldProduce => 0,
        Kinds::DeckColors => source.map_or(0, |source| s.deck_colors_of(t, source).0),
        Kinds::ColorsOfMatchingInGraveyard(filter) => {
            s.graveyard_colors(t, controller, *filter, &words)
        }
        Kinds::ColorsAmong(filter) => changes::colors_among(s, t, controller, filter, &words),
        Kinds::IfControlsColor(color) => {
            changes::colors_you_control(s, t, controller, &words) & (1 << color.index())
        }
        Kinds::Chosen => source
            .filter(|&source| s.is_current(source))
            .and_then(|source| super::chosen_color(s, source.slot))
            .map_or(0, |color| 1 << color.index()),
        Kinds::LastNoted => source.map_or(0, |source| super::noted_types(s, source)),
        // Each color to which its controller has devotion, for a copy whose player has yet to
        // choose one.
        Kinds::DevotionColor => match source {
            Some(source) => devotion::colors(s, t, source, controller)?,
            None => 0,
        },
        Kinds::DifferentColors => Colors::ALL.0,
        Kinds::LastNotedOf(_) | Kinds::Optional(_) => {
            unreachable!("a mana ability alone has these kinds, and makes its own mana")
        }
    })
}

/// How much mana of `kind` `term` adds now.
fn amount_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    term: &'static Term,
    kind: ManaColor,
) -> Result<L::Count, Full> {
    let mut scene = run.scene();
    if term.kinds != Kinds::DevotionColor {
        return scene.amount(term.amount);
    }
    // The color was chosen, and is no word for a text change to replace.
    scene.direct_words = Some(vellum_card::Words::NONE);
    scene.amount(Amount::Devotion {
        players: Players::You,
        colors: Colors(1 << kind.index()),
    })
}

/// Adds the mana of `term`, of a copy of a mana ability that resolves from the stack. Each player
/// chooses among `kinds` as the copy resolves (see [CR 608.2d]): "the player announces these while
/// applying the effect." They choose for each mana, or once for a term that adds mana of one
/// kind. All the choices come before the mana. Returns how much was added.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
fn add_choosing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    term: &'static Term,
    kinds: u8,
) -> Result<L::Count, Stop> {
    let mut picks = Vec::new();
    for player in run.in_turn_order(players) {
        if term.uniform || term.kinds == Kinds::DevotionColor || kinds.is_power_of_two() {
            let kind = choose(run, player, kinds, 1)?;
            picks.push((player, kind, amount_of(run, term, kind)?));
            continue;
        }
        let amount = amount_of(run, term, ManaColor::Colorless)?;
        let amount = amount.to_layout::<u32>().ok_or(Full::here())?;
        let mut left = kinds;
        for remaining in (1..=amount).rev() {
            if left == 0 {
                break;
            }
            let kind = choose(run, player, left, remaining)?;
            if term.kinds == Kinds::DifferentColors {
                left &= !(1 << kind.index());
            }
            picks.push((player, kind, L::Count::ONE));
        }
    }
    let mut added = L::Count::ZERO;
    for (player, kind, count) in picks {
        add_kind(run, player, kind, count)?;
        added = added.checked_add(count).ok_or(Full::here())?;
    }
    Ok(added)
}

/// Asks `player` for one of `kinds` of mana, with `remaining` left to choose. A single kind is no
/// choice.
fn choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    kinds: u8,
    remaining: u32,
) -> Result<ManaColor, Stop> {
    if kinds.is_power_of_two() {
        return Ok(ManaColor::ALL[kinds.trailing_zeros() as usize]);
    }
    let about = (run.resolution().entry.object())
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let (kind, purpose) = if kinds & (1 << ManaColor::Colorless.index()) == 0 {
        (ChosenKind::Color, Purpose::ManaColor)
    } else {
        (ChosenKind::ColorOrColorless, Purpose::ColorOrColorless)
    };
    let remaining = u16::try_from(remaining).unwrap_or_default();
    let prompt = Prompt::new(purpose).count(remaining).most(remaining);
    let (game, resolution) = run.resolving();
    let keep = |number: u16| u16::from(kinds) & (1 << number) != 0;
    let chosen = choices::catalog_among(game, resolution, player, kind, prompt, about, keep)?;
    let ChosenValue::Color(color) = chosen else {
        unreachable!("an answer among the kinds offered");
    };
    // Colorless is a set of no colors, and comes after the five colors.
    let place = color.0.trailing_zeros() as usize;
    Ok(ManaColor::ALL[place.min(ManaColor::Colorless.index())])
}

/// Adds `count` mana of `kind`. What an activated ability's mana may be spent on is noted by its
/// activation, and a copy's here (see CR 106.6).
fn add_kind<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    kind: ManaColor,
    count: L::Count,
) -> Result<(), Full> {
    let resolution = run.resolution();
    if resolution.from_stack
        && let Some(restriction) = resolution.ability.spend()
    {
        return add_restricted(run, player, kind, count, restriction, false);
    }
    let source = resolution.entry.object();
    let amount = L::Mana::try_from_u64(count.to_u64()).ok_or(Full::here())?;
    add_by(run, player, source, kind, amount)
}
