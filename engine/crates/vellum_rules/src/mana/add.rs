//! Adding mana ([CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064)).
//!
//! Implements: CR 106.3

use vellum_card::ManaGain;
use vellum_card::{
    Amount, ChosenKind, ColorChooser, Colors, Duration, Effect, FaceIx, ManaCost, ManaRestriction,
    OneColorTerms, Players, Prompt, TwoColorMana,
};
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::mana_memory::marks::maker;
use vellum_kernel::{Number, UnsignedNumber as _, chosen::ChosenValue};

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaSet, Purpose, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::state::ObjectRef;

/// Adds mana to a player's mana pool, as an effect of `source`
/// ([CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064)): "When an effect
/// instructs a player to add mana, that mana goes into a player's mana pool." Nothing
/// triggers on adding mana, so it skips the event pipeline.
#[inline]
pub fn add<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: Option<ObjectRef<L>>,
    color: ManaColor,
    amount: L::Mana,
) -> Result<(), Full> {
    let added = game.state.add_mana(player, source, color, amount)?;
    game.sink.note(added);
    super::mark(game.state, game.table, player, source, color, amount)
}

/// [`add`] for the spell or ability that `run` resolves, whose controller may have it add mana of another
/// color ([`vellum_card::ManaChange::ColoredBecomes`]).
#[inline]
pub(super) fn add_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    source: Option<ObjectRef<L>>,
    color: ManaColor,
    amount: L::Mana,
) -> Result<(), Full> {
    let you = run.you();
    let game = run.game();
    let color = super::recolored(game.state, game.table, you, color);
    add(game, player, source, color, amount)
}

/// [`ManaGain::Choice`](vellum_card::ManaGain::Choice): "[Player] adds [mana]" ([CR 106.3]): "A
/// spell or ability that produces mana instructs a player to add that mana", of the kind its
/// activator chose among those it produces. The outcome is the mana added.
///
/// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
pub(crate) fn add_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    mana: ManaSet,
) -> Result<Outcome<L>, Full> {
    let (source, color) = (run.resolution().entry.object(), run.resolution().mana);
    debug_assert!(mana.includes(color));
    let mut added = L::Count::ZERO;
    let amount = L::Mana::from(mana.amount);
    let count = L::Count::from(mana.amount);
    for player in run.in_turn_order(players) {
        add_by(run, player, source, color, amount)?;
        added = added.checked_add(count).ok_or(Full::here())?;
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// [`ManaGain::Product`](vellum_card::ManaGain::Product): "[Player] adds [the mana ability's
/// terms]" (see CR 106.3), each term's amount as it is now. A term of one kind adds that kind.
/// A term of several kinds adds the kind its activator chose as they activated the ability,
/// which must be one of them: the payments that choose a kind for each unit apart plan with
/// the terms themselves. The outcome is the mana added.
#[allow(clippy::too_many_lines, reason = "one arm per kind of mana")]
pub(crate) fn add_product_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let resolution = run.resolution();
    let (source, chosen) = (resolution.entry.object(), resolution.mana);
    let terms = resolution.ability.product();
    let mut added = L::Count::ZERO;
    for term in terms {
        let kind = match term.kinds {
            vellum_card::Kinds::Fixed(bits) if bits.is_power_of_two() => {
                vellum_card::ManaColor::ALL[bits.trailing_zeros() as usize]
            }
            vellum_card::Kinds::Fixed(bits) => {
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::CouldProduce(filter) => {
                let controller = run.resolution().entry.controller();
                let words = run.scene().words();
                let g = run.game();
                let bits =
                    super::changes::could_produce(g.state, g.table, controller, filter, &words);
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::ColorsCouldProduce(filter) => {
                let controller = run.resolution().entry.controller();
                let words = run.scene().words();
                let g = run.game();
                let colors = super::changes::colors_could_produce(
                    g.state, g.table, controller, filter, &words,
                );
                if colors == 0 {
                    continue;
                }
                debug_assert!(colors & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::CommanderIdentity => {
                let controller = run.resolution().entry.controller();
                let game = run.game();
                let bits = game.state.commander_identity(game.table, controller);
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::ColorsNotedInDraft(card) => {
                let controller = run.resolution().entry.controller();
                let bits = run.game().table.draft_notes(controller, card).colors.0;
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::ColorsOfExiledWithThis => {
                let g = run.game();
                let bits = source.map_or(0, |source| {
                    crate::objects::linked::exiled_colors(g.state, g.table, source)
                });
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::ColorsOfThis => {
                let g = run.game();
                let bits = source.map_or(0, |source| {
                    super::colors_of_source(g.state, g.table, source)
                });
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            // An outlet's, which adds them itself (`super::outlet`).
            vellum_card::Kinds::PaidCouldProduce => continue,
            vellum_card::Kinds::DeckColors => {
                let g = run.game();
                let bits = source.map_or(0, |source| g.state.deck_colors_of(g.table, source).0);
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::ColorsOfMatchingInGraveyard(filter) => {
                let controller = run.resolution().entry.controller();
                let words = run.scene().words();
                let g = run.game();
                let bits = g
                    .state
                    .graveyard_colors(g.table, controller, *filter, &words);
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::ColorsAmong(filter) => {
                let controller = run.resolution().entry.controller();
                let words = run.scene().words();
                let g = run.game();
                let bits =
                    super::changes::colors_among(g.state, g.table, controller, filter, &words);
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::IfControlsColor(color) => {
                let words = run.scene().words();
                let controller = run.resolution().entry.controller();
                let g = run.game();
                let bits = super::changes::colors_you_control(g.state, g.table, controller, &words);
                if bits & (1 << color.index()) == 0 {
                    continue;
                }
                color
            }
            vellum_card::Kinds::IfExiledWithThis(color) => {
                let g = run.game();
                let bits = source.map_or(0, |source| {
                    crate::objects::linked::exiled_colors(g.state, g.table, source)
                });
                if bits & (1 << color.index()) == 0 {
                    continue;
                }
                color
            }
            vellum_card::Kinds::Chosen => {
                let g = run.game();
                let Some(color) = source
                    .filter(|&r| g.state.is_current(r))
                    .and_then(|r| super::chosen_color(g.state, r.slot))
                else {
                    continue;
                };
                color
            }
            vellum_card::Kinds::LastNoted => {
                let bits = source.map_or(0, |source| super::noted_types(run.game().state, source));
                if bits == 0 {
                    continue;
                }
                debug_assert!(bits & (1 << chosen.index()) != 0);
                chosen
            }
            vellum_card::Kinds::DevotionColor => chosen,
            vellum_card::Kinds::DifferentColors
            | vellum_card::Kinds::LastNotedOf(_)
            | vellum_card::Kinds::Optional(_) => {
                unreachable!("a mana ability alone has these kinds, and makes its own mana")
            }
        };
        let amount = if term.kinds == vellum_card::Kinds::DevotionColor {
            vellum_card::Amount::Devotion {
                players: Players::You,
                colors: vellum_card::Colors(1 << kind.index()),
            }
        } else {
            term.amount
        };
        let mut scene = run.scene();
        if term.kinds == vellum_card::Kinds::DevotionColor {
            // The color was chosen, and is no word for a text change to replace.
            scene.direct_words = Some(vellum_card::Words::NONE);
        }
        let count = scene.amount(amount)?;
        let amount = L::Mana::try_from_u64(count.to_u64()).ok_or(Full::here())?;
        for player in run.in_turn_order(players) {
            add_by(run, player, source, kind, amount)?;
            added = added.checked_add(count).ok_or(Full::here())?;
        }
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// [`ManaGain::OfKind`](vellum_card::ManaGain::OfKind): "[Player] adds [amount]
/// mana of [kind]" (CR 106.4), by a spell or an ability that is no mana ability, of the one
/// kind it names. Mana with a restriction on what it may be spent on is kept with it
/// ([`add_restricted`]). The outcome is the mana added.
pub(crate) fn add_of_kind_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    kind: ManaColor,
    amount: Amount,
    spent_only: Option<&'static ManaRestriction>,
) -> Result<Outcome<L>, Full> {
    let source = run.resolution().entry.object();
    let count = run.scene().amount(amount)?;
    let amount = L::Mana::try_from_u64(count.to_u64()).ok_or(Full::here())?;
    let mut added = L::Count::ZERO;
    for player in run.in_turn_order(players) {
        match spent_only {
            Some(only) => add_restricted(run, player, kind, count, only, false)?,
            None => add_by(run, player, source, kind, amount)?,
        }
        added = added.checked_add(count).ok_or(Full::here())?;
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// [`ManaGain::Kept`](vellum_card::ManaGain::Kept):
/// "[Player] adds [amount] mana of [kind]. Until [end of turn or end of combat], you don't
/// lose this mana as steps and phases end." (see CR 702.189a) The mana goes into the pool as
/// any mana does, with a marker that the turn's step ends read (`turn::next_step`). The
/// outcome is the mana added.
#[cold]
#[inline(never)]
pub(crate) fn add_kept_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    kind: ManaColor,
    amount: Amount,
    until: Duration,
) -> Result<Outcome<L>, Full> {
    let source = run.resolution().entry.object();
    let count = run.scene().amount(amount)?;
    if count.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let mut added = L::Count::ZERO;
    for player in run.in_turn_order(players) {
        keep(run, player, source, kind, count, until)?;
        added = added.checked_add(count).ok_or(Full::here())?;
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// [`ManaGain::KeptRestricted`](vellum_card::ManaGain::KeptRestricted): "[Player] adds
/// [amount] mana of [kind]. This mana can't be spent to [...]. Until end of turn, you don't lose
/// this mana as steps and phases end." Each mana is an entry of the pool with its restriction
/// (see CR 106.6), which the turn's step ends keep until the cleanup step ends (see CR 514.2). The
/// outcome is the mana added.
#[cold]
#[inline(never)]
pub(crate) fn add_kept_restricted_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    kind: ManaColor,
    amount: Amount,
    spent_only: &'static ManaRestriction,
) -> Result<Outcome<L>, Full> {
    let count = run.scene().amount(amount)?;
    let mut added = L::Count::ZERO;
    for player in run.in_turn_order(players) {
        add_restricted(run, player, kind, count, spent_only, true)?;
        added = added.checked_add(count).ok_or(Full::here())?;
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// Adds `count` mana of `kind` to `player`'s pool, which they don't lose as steps and phases end
/// before `until` ([`crate::state::State::add_kept_mana`]).
fn keep<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    source: Option<ObjectRef<L>>,
    kind: ManaColor,
    count: L::Count,
    until: Duration,
) -> Result<(), Full> {
    let you = run.you();
    let game = run.game();
    let kind = super::recolored(game.state, game.table, you, kind);
    let event = (game.state).add_kept_mana(player, source, kind, count.to_u64(), until)?;
    game.sink.note(event);
    let amount = L::Mana::try_from_u64(count.to_u64()).ok_or(Full::here())?;
    super::mark(game.state, game.table, player, source, kind, amount)
}

/// What becomes of each mana chosen in a combination of colors: it goes into the pool, is kept
/// there until a duration ends ([`keep`]), or is kept with what it may be spent on
/// ([`add_restricted`], see CR 106.6).
#[derive(Clone, Copy)]
enum Chosen {
    Pool,
    Kept(Duration),
    Only(&'static ManaRestriction),
    /// Both: kept until the turn ends.
    KeptOnly(&'static ManaRestriction),
}

/// [`ManaGain::InAnyCombination`](vellum_card::ManaGain::InAnyCombination):
/// the player chooses the color of each mana, among `colors`, as the effect is applied (see
/// [CR 608.2d]): "the player announces these while applying the effect."
///
/// If several players add mana, they choose in turn order before any of it is added
/// (see [CR 101.4]): "Then the actions happen simultaneously." The resolution's answer
/// record replays the choices when the spell resumes. `then` says what becomes of each mana.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
fn add_in_any_combination_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    amount: Amount,
    colors: Colors,
    then: Chosen,
) -> Result<Outcome<L>, Stop> {
    let amount = run
        .scene()
        .amount(amount)?
        .to_layout::<u32>()
        .ok_or(Full::here())?;
    let source = run.resolution().entry.object();
    let about = source
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let kind = ChosenKind::Color;
    // Prompt counts are optional byte-sized display hints. The effect can still add
    // more mana in Large, where its amount and the answer record have room.
    let count = u16::try_from(amount).unwrap_or_default();
    let prompt = Prompt::new(Purpose::ManaColor).count(count);
    let mut picks = L::Queue::<(Seat, usize), 32>::default();
    let mut outcome = Outcome::NOTHING;
    for player in run.in_turn_order(players) {
        outcome = outcome.with(Outcome::of(Bitboard::EMPTY, amount)?)?;
        for remaining in (1..=amount).rev() {
            let prompt = prompt.most(u16::try_from(remaining).unwrap_or_default());
            let (game, resolution) = run.resolving();
            let ChosenValue::Color(color) =
                choices::catalog_among(game, resolution, player, kind, prompt, about, |i| {
                    colors.0 & (1 << i) != 0
                })?
            else {
                unreachable!("an answer among the colors offered");
            };
            picks.push((player, color.0.trailing_zeros() as usize))?;
        }
    }
    for &(player, kind) in picks.as_slice() {
        let color = ManaColor::ALL[kind];
        match then {
            Chosen::Pool => add_by(run, player, source, color, L::Mana::ONE)?,
            Chosen::Kept(until) => {
                keep(run, player, source, color, L::Count::ONE, until)?;
            }
            Chosen::Only(only) => {
                add_restricted(run, player, color, L::Count::ONE, only, false)?;
            }
            Chosen::KeptOnly(only) => {
                add_restricted(run, player, color, L::Count::ONE, only, true)?;
            }
        }
    }
    Ok(outcome)
}

/// [`add_in_any_combination_instruction`] as `effect` says: unrestricted, or of any color with
/// the restriction each mana keeps (see [CR 106.6]), which may outlast the steps and phases of the
/// turn with it.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
pub(crate) fn add_combination_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: Effect,
) -> Result<Outcome<L>, Stop> {
    let (players, amount, colors, then) = if let Effect::Mana(ManaGain::RestrictedCombination {
        player,
        amount,
        restriction,
    }) = effect
    {
        (player, amount, Colors::ALL, Chosen::Only(restriction))
    } else if let Effect::Mana(ManaGain::KeptRestrictedCombination {
        player,
        amount,
        restriction,
    }) = effect
    {
        (player, amount, Colors::ALL, Chosen::KeptOnly(restriction))
    } else if let Effect::Mana(ManaGain::InAnyCombination {
        player,
        amount,
        colors,
    }) = effect
    {
        (player, amount, colors, Chosen::Pool)
    } else {
        unreachable!("only mana in any combination of colors")
    };
    add_in_any_combination_instruction(run, players, amount, colors, then)
}

/// [`ManaGain::InAnyCombinationOf`](vellum_card::ManaGain::InAnyCombinationOf):
/// [`add_in_any_combination_instruction`] of the colors an object has, or had as an earlier
/// instruction moved it (see CR 608.2h). An object with no color adds none (see [CR 106.5]): "If
/// an ability would produce one or more mana of an undefined type, it produces no mana instead."
///
/// [CR 106.5]: https://yawgatog.com/resources/magic-rules/#R1065
#[cold]
#[inline(never)]
pub(crate) fn add_in_colors_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mana: vellum_card::ManaInColorsOf,
) -> Result<Outcome<L>, Stop> {
    let colors = run.scene().colors_of(mana.colors_of);
    if colors == Colors::NONE {
        return Ok(Outcome::NOTHING);
    }
    add_in_any_combination_instruction(run, mana.player, mana.count, colors, Chosen::Pool)
}

/// [`ManaGain::KeptInColors`](vellum_card::ManaGain::KeptInColors):
/// [`add_in_any_combination_instruction`] of mana that its player doesn't lose as steps and phases
/// end. Each mana has its own marker (see [`keep`]), so mana that was already in the pool is lost
/// as usual.
#[cold]
#[inline(never)]
pub(crate) fn add_kept_in_colors<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mana: vellum_card::KeptManaInColors,
) -> Result<Outcome<L>, Stop> {
    let until = Chosen::Kept(mana.until);
    add_in_any_combination_instruction(run, mana.player, mana.amount, mana.colors, until)
}

/// [`ManaGain::OfOneColor`](vellum_card::ManaGain::OfOneColor):
/// each player chooses one color while the effect resolves (see [CR 608.2d]):
/// "the player announces these while applying the effect."
/// The choice is among [`OneColorTerms::colors`]: "add {U}, {R}, or {W}".
/// If several players choose, they do so in turn order before any mana is added
/// (see [CR 101.4]): "Then the actions happen simultaneously."
/// Where the controller of the spell or ability chooses ([`ColorChooser::You`]), they choose
/// once, whoever adds the mana. Mana with a restriction on what it may be spent on is kept
/// with it (see [`crate::mana::remembered`]), and mana that isn't lost as steps and phases end is
/// marked so ([`keep`]).
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(crate) fn add_of_one_color_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    amount: Amount,
    terms: OneColorTerms,
    optional: bool,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(amount)?;
    if count.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let amount = L::Mana::try_from_u64(count.to_u64()).ok_or(Full::here())?;
    let source = run.resolution().entry.object();
    let about = source
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let total = u16::try_from(count.to_u64()).unwrap_or(u16::MAX);
    let prompt = one_color_prompt(total);
    let mut picks = L::Queue::<(Seat, usize), 32>::default();
    let mut added = L::Count::ZERO;
    let mut yours = None;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let chooser = match terms.chooser {
            ColorChooser::Recipient => player,
            ColorChooser::You => resolution.entry.controller(),
        };
        let chosen = if let Some(chosen) = yours {
            chosen
        } else if optional {
            let Some(chosen) = choices::optional_mana_color(
                game,
                resolution,
                chooser,
                prompt,
                about,
                terms.colors,
            )?
            else {
                continue;
            };
            chosen
        } else {
            choices::catalog_among(
                game,
                resolution,
                chooser,
                ChosenKind::Color,
                prompt,
                about,
                |number| terms.colors.0 & (1 << number) != 0,
            )?
        };
        if terms.chooser == ColorChooser::You {
            yours = Some(chosen);
        }
        let ChosenValue::Color(color) = chosen else {
            unreachable!("an answer among the five colors");
        };
        picks.push((player, color.0.trailing_zeros() as usize))?;
        added = added.checked_add(count).ok_or(Full::here())?;
    }
    for &(player, kind) in picks.as_slice() {
        let color = ManaColor::ALL[kind];
        if let Some(until) = terms.kept {
            keep(run, player, source, color, count, until)?;
            continue;
        }
        let Some(restriction) = terms.spent_only else {
            add_by(run, player, source, color, amount)?;
            continue;
        };
        add_restricted(run, player, color, count, restriction, false)?;
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// Has `player` choose the color of the `amount` of mana they add, while an ability that lets them
/// choose it resolves (see CR 608.2d), and returns it.
pub(crate) fn choose_color<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    amount: L::Mana,
) -> Result<ManaColor, Stop> {
    let source = run.resolution().entry.object();
    let about = source
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let total = u16::try_from(amount.to_u64()).unwrap_or(u16::MAX);
    let prompt = one_color_prompt(total);
    let (game, resolution) = run.resolving();
    let kind = ChosenKind::Color;
    let chosen = choices::catalog_among(game, resolution, player, kind, prompt, about, |_| true)?;
    let ChosenValue::Color(color) = chosen else {
        unreachable!("an answer among the five colors");
    };
    Ok(ManaColor::ALL[color.0.trailing_zeros() as usize])
}

/// The question which color `total` mana of one color is. A single mana has the same prompt as a
/// one-mana combination.
fn one_color_prompt(total: u16) -> Prompt {
    Prompt::new(Purpose::ManaColor)
        .count(total)
        .most(u16::from(total == 1))
}

/// [`ManaGain::TwoColors`](vellum_card::ManaGain::TwoColors): the player chooses a
/// color, then another that is not the first, while the effect resolves (see
/// [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player announces
/// these while applying the effect."
#[cold]
#[inline(never)]
pub(crate) fn add_two_colors_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mana: TwoColorMana,
) -> Result<Outcome<L>, Stop> {
    let source = run.resolution().entry.object();
    let about = source
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let mut colors = Colors::ALL.0;
    let mut picks = L::Queue::<(Seat, usize), 32>::default();
    let mut added = L::Count::ZERO;
    for player in run.in_turn_order(mana.player) {
        for count in [mana.first, mana.second] {
            let prompt = Prompt::new(Purpose::ManaColor).count(u16::from(count));
            let (game, resolution) = run.resolving();
            let chosen = choices::catalog_among(
                game,
                resolution,
                player,
                ChosenKind::Color,
                prompt,
                about,
                |number| colors & (1 << number) != 0,
            )?;
            let ChosenValue::Color(color) = chosen else {
                unreachable!("an answer among the five colors");
            };
            colors &= !color.0;
            picks.push((player, color.0.trailing_zeros() as usize))?;
        }
        colors = Colors::ALL.0;
    }
    for (n, &(player, kind)) in picks.as_slice().iter().enumerate() {
        let count = if n % 2 == 0 { mana.first } else { mana.second };
        let count = L::Count::from(count);
        let color = ManaColor::ALL[kind];
        added = added.checked_add(count).ok_or(Full::here())?;
        if let Some(restriction) = mana.spent_only {
            add_restricted(run, player, color, count, restriction, false)?;
        } else {
            let amount = L::Mana::try_from_u64(count.to_u64()).ok_or(Full::here())?;
            add_by(run, player, source, color, amount)?;
        }
    }
    Ok(Outcome::of_count(Bitboard::EMPTY, added))
}

/// Adds `count` mana of `color` that may be spent only as `restriction` says, one entry for each
/// mana (see CR 106.6, [`crate::mana::remembered`]). Its source is the card of the resolving
/// spell or ability, wherever that is by now. With `kept`, its player doesn't lose it as steps
/// and phases end until end of turn.
#[cold]
#[inline(never)]
fn add_restricted<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    color: ManaColor,
    count: L::Count,
    restriction: &'static ManaRestriction,
    kept: bool,
) -> Result<(), Full> {
    let source = run.resolution().entry.object();
    let card = run.resolution().entry.card();
    let words = run.scene().words();
    let you = run.you();
    let game = run.game();
    let color = super::recolored(game.state, game.table, you, color);
    let words = super::remembered::kept_words(game.state, &words)?;
    let marks = source.map_or(0, |source| super::marks_of(game.state, game.table, source));
    let restriction = game.table.restriction_id(restriction).expect("numbered");
    let mana = RememberedMana {
        color,
        restriction: if kept {
            restriction.until_end_of_turn()
        } else {
            restriction
        },
        chosen_type: RememberedMana::<L>::NO_TYPE,
        marks,
        source: card,
        maker: source.and_then(|source| maker(marks, source)),
        words,
    };
    for _ in 0..count.to_u64() {
        let event = game.state.add_remembered_mana(player, source, mana)?;
        game.sink.note(event);
    }
    Ok(())
}

/// The mana cost of the milled `card`. Once it has left the zone it was milled to, the card's
/// own printed cost, both halves of a split card: whatever it has become since is another object
/// (see CR 608.2h).
#[allow(clippy::disallowed_methods, reason = "reads the card as printed")]
fn milled_cost<L: Layout>(run: &Run<'_, '_, L>, card: ObjectRef<L>) -> ManaCost {
    let (state, t) = (run.state(), run.scene().t);
    if state.is_current(card) {
        return state.copiable(card.slot).mana_cost(t);
    }
    let def = t.def(state.definition(card.slot).record(t).0);
    let cost = def.front().cost;
    if def.shape.is_split() {
        cost.plus(def.face(FaceIx::BACK).cost)
    } else {
        cost
    }
}

/// [`KeywordEffect::ManaOfMilledSymbols`](vellum_card::KeywordEffect::ManaOfMilledSymbols):
/// one mana of each colored mana symbol in the mana cost of the card the ability's cost milled
/// (see CR 608.2k), which the ability's stack entry keeps. The card's mana cost is read wherever
/// it went. A hybrid symbol adds one mana of either of its colors, chosen as the ability
/// resolves (see CR 608.2d), and every choice is made before any mana is added.
#[cold]
#[inline(never)]
pub(crate) fn add_milled_symbols<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(card) = run.scene().paid_object() else {
        return Ok(Outcome::NOTHING);
    };
    let cost = milled_cost(run, card);
    let source = run.resolution().entry.object();
    let about = source
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let monocolored = cost.hybrid.monocolored();
    let mut picks = L::Queue::<(Seat, usize), 32>::default();
    for player in run.in_turn_order(players) {
        for (colors, count) in cost.hybrid.pairs() {
            for _ in 0..count {
                let prompt = Prompt::new(Purpose::ManaColor).count(1).most(1);
                let (game, resolution) = run.resolving();
                let ChosenValue::Color(color) = choices::catalog_among(
                    game,
                    resolution,
                    player,
                    ChosenKind::Color,
                    prompt,
                    about,
                    |i| colors & (1 << i) != 0,
                )?
                else {
                    unreachable!("an answer among the colors offered");
                };
                picks.push((player, color.0.trailing_zeros() as usize))?;
            }
        }
    }
    let mut added = 0_u32;
    for player in run.in_turn_order(players) {
        for (i, &color) in ManaColor::ALL.iter().take(5).enumerate() {
            let count = u64::from(cost.symbols[i]) + u64::from(monocolored.count(i));
            if count > 0 {
                let amount = L::Mana::try_from_u64(count).ok_or(Full::here())?;
                add_by(run, player, source, color, amount)?;
                added += u32::try_from(count).map_err(|_| Full::here())?;
            }
        }
    }
    for &(player, kind) in picks.as_slice() {
        add_by(run, player, source, ManaColor::ALL[kind], L::Mana::ONE)?;
        added += 1;
    }
    Ok(Outcome::of(Bitboard::EMPTY, added)?)
}
