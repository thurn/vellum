//! The prompt bar: what the open prompt asks and its buttons, each as the session sent it
//! (docs/vellum-3d.md, "Elements"). Its words, which buttons it has and whether each can be
//! pressed are the session's.

use glam::Vec2;
use vellum_protocol::prompt::{ButtonId, PromptButton, PromptView, Purpose, ShapeBody};

use super::question::{bar_column, question_title};
use super::{Controls, Message, acting_for, dock_sized, title};
use crate::hud::HudIn;
use crate::hud::placement_scene::rect;
use crate::prompts::number::inline_confirm;
use crate::prompts::{Piles, bar_buttons, covers_table, holds_up};
use kit_base::tokens::{shadow, size, type_style};
use kit_ui::element::{Align, Anchor, Element, LayerDepth, TextAlign, column, holder, row, text};
use kit_ui::widgets::{self, icon_button, icons};

mod beside;
mod modes;
mod narrow;
mod piles;
mod pill;
mod shaded;
mod sizes;
mod slots;
mod stickers;
mod waiting;
use slots::{BESIDE_DOCK, LOWERED_STRIP, LOWEST_STRIP, PromptSlots, STACKED_MIDDLES, table_rows};
pub use waiting::OPPONENTS_TURN;
pub(super) use waiting::waiting;

/// The desktop bar stacks actions above the turn button, with Pass On beside it and
/// its caption below. The prompt's question appears where its shape places it.
/// A viewer controlling the opponent sees "For opponent" before that question
/// ([CR 724.5](https://yawgatog.com/resources/magic-rules/#R7245): "While controlling
/// another player, a player makes all choices and decisions the controlled player is
/// allowed to make or is told to make by the rules or by any objects.").
pub(super) fn bar(prompt: &PromptView, input: &HudIn, controls: Option<Controls>) -> Element {
    // The avatar chooser has just an instruction. Use the single line that both the
    // desktop heading and the phone pill reserve for a question.
    let mut single;
    let prompt = if prompt.is(Purpose::ChoosePlayer) && prompt.title.is_empty() {
        single = prompt.clone();
        single.title = std::mem::take(&mut single.subtitle);
        &single
    } else if let Some(instruction) = crate::prompts::pick::instruction(prompt) {
        single = prompt.clone();
        single.subtitle = instruction;
        &single
    } else if let Some(heading) = super::title::attack_target(input) {
        single = prompt.clone();
        single.title = heading;
        &single
    } else {
        prompt
    };
    // The opening screen writes what an opening hand's actions ask over their cards.
    let opening_writes = prompt.is(Purpose::OpeningHand);
    let chooser_writes = crate::prompts::mode::ways_with_centered_controls(prompt, input);
    let asks = if opening_writes || chooser_writes {
        String::new()
    } else {
        title(prompt, input.words, input.view.is_some_and(acting_for))
    };
    let held_up = holds_up(prompt);
    let question = matches!(prompt.body, ShapeBody::YesNo { .. });
    let slots = PromptSlots::new(input, held_up || covers_table(prompt)).map(|slots| PromptSlots {
        keep_clear: crate::prompts::split::ends_area(prompt, input)
            .or_else(|| crate::prompts::order::row_area(prompt, input))
            .or_else(|| crate::prompts::catalog::types_area(prompt, input)),
        ways: crate::prompts::mode::ways_area(prompt, input),
        ..slots
    });
    // Venture choices use the modes chooser, with labels supplied by the session.
    if uses_modes(prompt.purpose)
        && (slots.is_some() || crate::prompts::modal_selection(prompt).is_some())
    {
        return modes::view(prompt, &asks, slots.as_ref(), input);
    }
    if let Some(slots) = slots {
        let mut bar = floating_bar(prompt, &asks, controls, &slots, held_up, input);
        // A resolving spell's target arrows can cross the question while the player
        // picks a permanent on the table, as when encoding a spell with cipher.
        let table_pick = !held_up && matches!(prompt.body, ShapeBody::Pick { .. });
        if (question && held_up) || (table_pick && !asks.is_empty()) {
            bar.layer_depth = LayerDepth::AboveCards;
        }
        return bar;
    }
    // On desktop the short icon list sits under the same centered heading as a
    // card browser (UrGalw_f35w 45:18.5). Mana wheels keep their own controls.
    if matches!(prompt.body, ShapeBody::Catalog { mana: None, .. })
        && matches!(
            prompt.purpose,
            Purpose::Color
                | Purpose::ColorOrColorless
                | Purpose::ArtifactOrColor
                | Purpose::BasicLandType
                | Purpose::CardType
                | Purpose::Parity
                | Purpose::Direction
        )
    {
        return super::heading::browser(prompt, &asks, input);
    }
    if held_up
        && matches!(
            prompt.purpose,
            Purpose::Scry
                | Purpose::Surveil
                | Purpose::Explore
                | Purpose::Separate
                | Purpose::SeparateRevealed
                | Purpose::BlockerPile
                | Purpose::ChoosePile
                | Purpose::ChooseRevealedPile
                | Purpose::ExiledPiles
                | Purpose::ExileCost
                | Purpose::ExileOtherCost
                | Purpose::Process
                | Purpose::TimeTravel
                | Purpose::ForageCost
                | Purpose::Forage
                | Purpose::CostChoice
        )
    {
        return super::heading::browser(prompt, &asks, input);
    }
    if Piles::of(prompt).is_some_and(Piles::is_reveal_pick) {
        return super::heading::reveal_bar(prompt, &asks, input);
    }
    let centred = (question && !held_up) || super::heading::over_table(prompt, input.view);
    if let Some(heading) = input.profile.data().hud.heading.filter(|_| centred) {
        return super::heading::bar(prompt, &asks, input, controls, heading);
    }
    let mut dock = action_dock(prompt, &asks, input, controls, chooser_writes);
    if question && held_up {
        // `question_shade` lies over the HUD, and the answers stand over it.
        dock.layer_depth = LayerDepth::AboveCards;
    }
    dock
}

fn action_dock(
    prompt: &PromptView,
    asks: &str,
    input: &HudIn,
    controls: Option<Controls>,
    chooser_writes: bool,
) -> Element {
    let inline = inline_confirm(prompt);
    let question = matches!(prompt.body, ShapeBody::YesNo { .. });
    let payment_heading = super::heading::payment(prompt, asks, input);
    let fitted_dock = question || prompt.is(Purpose::Discard);
    let title = (!asks.is_empty() && payment_heading.is_none()).then(|| {
        let title_length = input.words.format(&prompt.title).chars().count();
        // A long question takes the compact type in any dock, so that at a large font scale
        // it does not wrap to a height that covers the permanents above the dock.
        let long = super::question::is_long_question(title_length, input.font_scale);
        if fitted_dock || long {
            let mut title = question_title(asks, long, input);
            if controls.is_some() {
                title.style.width = None;
                title.style.margin[3] = 0.0;
            }
            title
        } else {
            text(asks)
                .style(type_style::TITLE)
                .text_align(TextAlign::Center)
        }
    });
    let subtitle =
        (payment_heading.is_none() && !prompt.is(Purpose::OpeningHand) && !chooser_writes)
            .then(|| subtitle(prompt, input.words, type_style::BODY.size))
            .flatten();
    if let Some(candidates) = crate::prompts::candidates::bar_buttons(prompt, input) {
        return super::heading::candidate_dock(&candidates, title, subtitle, controls, input);
    }
    let buttons: Vec<&PromptButton> = bar_buttons(prompt)
        .filter(|button| Some(button.id) != inline.map(|button| button.id))
        .filter(|button| {
            !(chooser_writes && (button.id == ButtonId::Decline || prompt.is(Purpose::Madness)))
        })
        .collect();
    // Retargeting puts Decline above Submit (`3SEgIYXJgdQ 44:57.5`).
    let forward = buttons
        .iter()
        .copied()
        .find(|b| b.primary && !prompt.is(Purpose::Retarget));
    let pass_on = buttons.iter().copied().find(|b| b.id == ButtonId::PassOn);
    let same = |a: Option<&PromptButton>, b: &PromptButton| a.is_some_and(|a| a.id == b.id);
    // The other buttons stack bottom first, as in the web's reversed `.dock-buttons` column.
    let mut stacked: Vec<&PromptButton> = (buttons.iter().copied())
        .filter(|b| !same(forward, b) && !same(pass_on, b))
        .collect();
    // Arena stacks Cancel above a disabled "Submit 0" (`wfp-8kqgsgk` 14:27).
    let at = |id| stacked.iter().position(|b| b.id == id);
    if let (Some(cancel), Some(confirm)) = (at(ButtonId::Cancel), at(ButtonId::Confirm))
        && cancel < confirm
    {
        let submit = stacked.remove(confirm);
        stacked.insert(cancel, submit);
    }
    let others: Vec<Element> = (stacked.into_iter().rev())
        .map(|b| dock_sized(super::heading::action_button(b, input.words, false)))
        .collect();
    let shortcut = super::shortcut::label(prompt, input);
    let rows = others.len() + usize::from(forward.is_some()) + usize::from(shortcut.is_some());
    let under = rows + usize::from(controls.is_some());
    let heights = rows as f32 * size::BUTTON_HEIGHT
        + controls.as_ref().map_or(0.0, |controls| controls.size.1);
    let words: Vec<_> = [
        title.as_ref().map(|_| type_style::TITLE),
        subtitle.as_ref().map(|_| type_style::BODY),
    ]
    .into_iter()
    .flatten()
    .collect();
    let gaps = (under + words.len()).saturating_sub(1);
    let gap = super::question::row_gap(heights, gaps, &words, input);
    let below = heights + under as f32 * gap;
    let clear = |words: Element| super::question::clear_back_row(words, below, input);
    let (title, subtitle) = (title.map(clear), subtitle.map(clear));
    // The stepper for X, replicate or multikicker stands with its question over Cancel.
    let (above, below) = if inline.is_some() {
        (controls, None)
    } else {
        (None, controls)
    };
    let dock = bar_column(input)
        .gap(gap)
        .children(title)
        .children(subtitle)
        .children(payment_heading)
        .children(above.map(|controls| controls.element))
        .children(others)
        .children(below.map(|controls| controls.element))
        .children(shortcut.iter().map(|label| super::shortcut::docked(label)))
        .children(forward.map(|forward| super::heading::dock_forward(forward, pass_on, input)));
    if fitted_dock && input.profile.fitted_stage().is_some() {
        return widgets::fit_dock_to_stage(dock, input.profile.fitted_stage());
    }
    super::question::scale_short_dock(dock, input.profile)
}

pub(super) use super::question::subtitle;

/// The left edge of the floating bar's buttons at the dock's right edge, such as a chooser's
/// Done, which grow with their labels. What shares their line ends before it.
pub(super) fn buttons_left(prompt: &PromptView, input: &HudIn) -> Option<f32> {
    let slots = PromptSlots::new(input, false)?;
    let widest = bar_buttons(prompt)
        .map(|button| slots.label_width(button))
        .reduce(f32::max)?;
    Some(slots.dock.right() - widest - slots.metrics.gap)
}

/// Place the optional pass button, with its label, at the turn action's left and its caption
/// below.
pub fn turn_action(
    pressed: Element,
    pass_on: Option<(&PromptButton, &str)>,
    caption: &str,
) -> Element {
    let pass_on = pass_on.map(|(button_view, label)| {
        widgets::pass_on(label, size::BUTTON_HEIGHT)
            .enabled(button_view.enabled)
            .on_press(Message::Button(button_view.id))
    });
    widgets::dock_action(pressed, pass_on, caption)
}

/// The prompt bar on the phone layout, as the web interface's `PhonePromptDock` and
/// `PhonePromptOver` (`ui/src/stage/PromptBar.tsx`) compose it from the same buttons:
///
/// - The button the prompt puts forward stands at the right of the viewer's strip, where the
///   turn button is, with the one that passes on beside it. When the viewer's hand holds more
///   cards than one fan has room for, its back row stands in the strip, so the dock rises
///   above the hand's top and leaves each card a strip to press.
/// - Its other buttons, and a number's steps, are stacked over the dock. While the prompt holds
///   cards up and puts no button forward, they stand on the dock's line instead, so that they
///   stay clear of the cards the tray lays out over the viewer's rows (`table::phone::tray`).
/// - Where a permanent of the viewer's back row reaches a little way under the stacked buttons,
///   they are narrowed to the room right of it (`narrow::strip_beside_rows`).
/// - Where the raised dock or the stacked buttons would still stand over a permanent of the viewer's
///   back row, which they would leave without a square to press, they stand in the middle band
///   instead, if they fit there clear of every card and the phase icon: the dock at the band's
///   right end, and the stacked buttons there, beside the dock, or at the band's left end.
///   The pill is narrowed to the room between them. Where the middle band has no such room and no
///   button stands in the dock, the stacked buttons move down instead, as far as the top of the
///   viewer's hand if they must. Where no place is clear, they stand in the one of these that
///   covers the least of the cards. A secondary button can also fit beside the dock when it
///   would cover cards above it. On a table whose players share their
///   piles, the band starts right of the shared piles' column.
/// - What it asks, `asks`, is a pill on the middle band's line, as Arena writes it across the
///   middle of its table, or at the nearest height clear of every card where one lies on that
///   line. While the prompt holds cards up, or lists what it asks
///   about over the table, the table lies under a shade and the pill stands over the strip,
///   beside the stacked buttons. The pill lets the pointer through, so it never covers a card
///   the prompt picks.
fn floating_bar(
    prompt: &PromptView,
    asks: &str,
    controls: Option<Controls>,
    slots: &PromptSlots,
    held_up: bool,
    input: &HudIn,
) -> Element {
    let candidate_buttons = crate::prompts::candidates::bar_buttons(prompt, input);
    let inline = inline_confirm(prompt);
    let mut buttons: Vec<&PromptButton> = bar_buttons(prompt)
        .filter(|button| Some(button.id) != inline.map(|button| button.id))
        .collect();
    let forward = buttons
        .iter()
        .copied()
        .find(|b| b.primary || (inline.is_some() && b.id == ButtonId::Cancel));
    let forward_candidate = candidate_buttons
        .as_deref()
        .and_then(|l| l.iter().find(|b| b.primary));
    let pass_on = buttons
        .iter()
        .copied()
        .find(|b| b.id == ButtonId::PassOn && !b.primary);
    // A number's Cancel has its own place (`narrow::number_in_dock`).
    let docked_cancel = forward.filter(|_| inline.is_none()).and_then(|forward| {
        narrow::cancel_in_dock(slots, forward, &mut buttons, controls.as_ref())
    });
    let others = (buttons.iter().copied())
        .filter(|b| Some(b.id) != forward.map(|f| f.id) && Some(b.id) != pass_on.map(|p| p.id));
    let other_candidates = candidate_buttons
        .as_deref()
        .into_iter()
        .flatten()
        .filter(|b| !b.primary);
    let (gap, height) = (slots.metrics.gap, slots.dock.height);
    let (mut beside_right, mut beside_left) = (0.0, 0.0);
    let (mut dock_left, mut dock_bottom) = (slots.dock.right(), slots.dock_bottom());
    let (stepper_box, cancel) = inline
        .and(forward)
        .zip(controls.as_ref())
        .and_then(|(cancel, controls)| narrow::number_in_dock(slots, cancel, controls))
        .unzip();
    let mut dock = cancel.or_else(|| {
        place_floating_dock(
            prompt,
            forward,
            forward_candidate,
            pass_on,
            docked_cancel,
            slots,
            &mut beside_right,
            (&mut dock_left, &mut dock_bottom),
        )
    });
    let controls_size = controls.as_ref().map(|controls| controls.size);
    let shortcut = super::shortcut::label(prompt, input);
    let more = column()
        .name("more")
        .gap(gap)
        .align_items(Align::Stretch)
        .children(controls.map(|controls| controls.element))
        .children(others.clone().map(|button| slots.button(button)))
        .children(
            other_candidates
                .clone()
                .map(|b| slots.sized(super::heading::candidate_button(b, false))),
        )
        .children(slots.shortcut_buttons(shortcut.as_slice()));
    let strip_over = slots.strip_over(beside_right, dock_bottom);
    let over = if held_up && dock.is_none() {
        dock_bottom
    } else {
        strip_over
    };
    let more = (!more.children.is_empty()).then(|| {
        if let Some((bounds, (width, _))) = stepper_box.zip(controls_size) {
            return narrow::place_number(slots, more, bounds, width);
        }
        let size = others
            .map(|b| (slots.label_width(b), height))
            .chain(other_candidates.map(|b| (slots.button_width(&b.label), height)))
            .chain(slots.shortcut_sizes(shortcut.as_slice()))
            .chain(controls_size)
            .fold(
                (slots.metrics.button_min_width, -gap),
                |(w, t), (bw, bh)| (w.max(bw), t + bh + gap),
            );
        place_floating_more(
            prompt,
            more,
            size,
            over,
            (dock.as_mut(), &mut dock_left, dock_bottom),
            controls_size.is_none(),
            slots,
            &mut beside_left,
            &mut beside_right,
        )
    });
    let (edges, beside) = ((strip_over, dock_left), (beside_left, beside_right));
    let pill = pill::in_bar(asks, prompt, slots, edges, beside);
    let phase = slots.phase_icon(pill.as_ref().map(|(_, bounds)| *bounds));
    // The pill comes first, so that the buttons are drawn over it where they meet.
    holder()
        .name(super::NAME)
        .children(pill.map(|(pill, _)| pill))
        .children(more)
        .children(dock)
        .children(phase)
}

/// Whether the prompt bar for `input`'s prompt draws the phase icon in the middle band, in place
/// of the game screen's furniture: while it stands on a table it does not shade, so that it can
/// leave the icon out where its pill needs the icon's room. In a crowded band, the pill beside
/// the icon and the bar's buttons can be too narrow for the longest word of what it asks.
#[must_use]
pub fn draws_phase(input: &HudIn) -> bool {
    !input.browser_hidden
        && input.prompt.is_some_and(|prompt| {
            let held = holds_up(prompt) || covers_table(prompt);
            !held && PromptSlots::new(input, held).is_some_and(|slots| slots.phase_icon.is_some())
        })
}

#[expect(
    clippy::too_many_arguments,
    reason = "places stacked floating bar controls"
)]
fn place_floating_more(
    prompt: &PromptView,
    mut more: Element,
    (width, tall): (f32, f32),
    over: f32,
    (dock, dock_left, dock_bottom): (Option<&mut Element>, &mut f32, f32),
    buttons_only: bool,
    slots: &PromptSlots,
    beside_left: &mut f32,
    beside_right: &mut f32,
) -> Element {
    let (gap, left, right) = (slots.metrics.gap, slots.bar.x, slots.dock.right());
    more.style.height = matches!(prompt.body, ShapeBody::Catalog { .. }).then_some(tall);
    let beside = if *beside_right > 0.0 {
        *beside_right + gap
    } else {
        0.0
    };
    let below_stack =
        inline_confirm(prompt).and_then(|_| narrow::number_below_stack(slots, (width, tall), over));
    // Buttons narrow to a button's least width and wrap their words. A payment stepper narrows
    // its amount button, to as narrow as a step.
    let least = if buttons_only {
        Some(slots.metrics.button_min_width)
    } else {
        narrow::least_stepper_width(&more, width)
    };
    let (slot, mut placed) = below_stack.map_or_else(
        || {
            let strip = |foot| rect(right - width, foot - tall, width, tall);
            // Last, when no button stands in the dock, the strip lowered into the dock's row, and
            // then as far as the hand. The strip starts above that row, where a shared deck's
            // stack or a card in the viewer's back row can reach into it.
            let mut candidates = [None; BESIDE_DOCK];
            candidates[..STACKED_MIDDLES].copy_from_slice(&slots.stacked_middles(
                right - beside - width,
                width,
                tall,
                least,
            ));
            let lowered = (dock.is_none() && dock_bottom > over).then_some(dock_bottom);
            candidates[LOWERED_STRIP - 1] = lowered.map(strip);
            candidates[LOWEST_STRIP - 1] = lowered.map(|foot| strip(slots.lowest_foot(foot)));
            if !slots.held
                && buttons_only
                && more.children.len() == 1
                && beside == 0.0
                && dock.as_ref().is_some_and(|dock| dock.children.len() == 1)
            {
                candidates[BESIDE_DOCK - 1] =
                    narrow::beside_dock(slots, (*dock_left, dock_bottom), width);
            }
            let over_dock = if buttons_only {
                narrow::strip_beside_rows(slots, strip(over))
            } else {
                strip(over)
            };
            let (index, bounds) = slots.place(
                "stacked prompt controls",
                "prompt.stacked",
                over_dock,
                candidates,
            );
            // The lowered strip is fitted as the strip is, not as a place on the middle band.
            (
                if (LOWERED_STRIP..=LOWEST_STRIP).contains(&index) {
                    0
                } else {
                    index
                },
                bounds,
            )
        },
        |bounds| (0, bounds),
    );
    match slot {
        1 | 3 | 4 | 7 | 8 => *beside_right = right - placed.x,
        2 | 5 | 6 | 9 | 10 => *beside_left = placed.right() - left,
        _ => {}
    }
    if slot == BESIDE_DOCK
        && let Some(dock) = dock
    {
        *dock_left = placed.right() + gap;
        narrow::fit_dock_pair(slots, right - *dock_left, placed.width, dock, &mut more);
    }
    placed = narrow::fit(slots, slot, placed, &mut more, (buttons_only, width));
    if prompt.is(Purpose::Attack) && matches!(prompt.body, ShapeBody::Mode { .. }) {
        narrow::fit_attack_names(slots, &mut more, &mut placed);
    }
    // Later controls such as division steppers keep clear of this stack.
    if let Some(scene) = slots.scene {
        scene.register_prompt_stack(placed);
    }
    more.anchor = Some(Anchor::Point(
        Vec2::new(placed.right(), placed.bottom()),
        Vec2::ONE,
    ));
    more
}

#[expect(clippy::too_many_arguments, reason = "places the floating bar's dock")]
fn place_floating_dock(
    prompt: &PromptView,
    forward: Option<&PromptButton>,
    forward_candidate: Option<&crate::prompts::candidates::CandidateButton>,
    pass_on: Option<&PromptButton>,
    cancel: Option<(Element, f32)>,
    slots: &PromptSlots,
    beside_right: &mut f32,
    (dock_left, dock_bottom): (&mut f32, &mut f32),
) -> Option<Element> {
    if forward.is_none() && forward_candidate.is_none() && pass_on.is_none() {
        return None;
    }
    let (gap, height, right) = (slots.metrics.gap, slots.dock.height, slots.dock.right());
    let mut dock = if let Some(b) = forward_candidate {
        row()
            .name(super::DOCK)
            .gap(gap)
            .align_items(Align::Center)
            .child(slots.sized(super::heading::candidate_button(b, true)))
    } else {
        dock(forward, pass_on, slots)
    };
    dock.style.height = matches!(prompt.body, ShapeBody::Catalog { .. }).then_some(height);
    let pass_on_width = pass_on.map_or(0.0, |_| height + gap);
    let width = forward_candidate.map_or(0.0, |b| slots.button_width(&b.label) + gap)
        + forward.map_or(0.0, |b| slots.label_width(b) + gap)
        + pass_on.map_or(0.0, |_| height);
    let width = width + cancel.as_ref().map_or(0.0, |(_, width)| *width);
    if let Some((button, _)) = cancel {
        dock.children.insert(0, button);
    }
    // A large hand can push the priority buttons over the lands while the stack fills
    // the right end of the middle band. Try the other end before covering a card.
    let spare = prompt
        .is(Purpose::Priority)
        .then(|| slots.middle(slots.middle_start(), width, height))
        .flatten();
    let (placed, slot) = slots.dock("dock", width, None, spare);
    let placed = narrow::fit_dock(slots, slot, placed, &mut dock, pass_on_width);
    *dock_left = placed.x;
    if slot != 0 {
        *beside_right = right - placed.x;
    } else {
        *dock_bottom = placed.bottom();
    }
    dock.anchor = Some(Anchor::Point(
        Vec2::new(placed.right(), placed.y + height / 2.0),
        Vec2::new(1.0, 0.5),
    ));
    Some(dock)
}

/// The dock: the button a prompt puts forward, drawn as the primary button, and the one that
/// passes on beside it.
fn dock(
    forward: Option<&PromptButton>,
    pass_on: Option<&PromptButton>,
    slots: &PromptSlots,
) -> Element {
    row()
        .name(super::DOCK)
        .gap(slots.metrics.gap)
        .align_items(Align::Center)
        .children(forward.map(|button| slots.button(button)))
        .children(pass_on.map(|button_view| {
            // The web's pass-on button is not an icon button: its face (`.pass-on-face` in
            // `controls.css`) casts no box shadow.
            icon_button(icons::PASS_ON, &slots.words.format(&button_view.label))
                .box_shadow(Vec::new())
                .drop_shadow(shadow::PASS_ON.to_vec())
                .enabled(button_view.enabled)
                .on_press(Message::Button(button_view.id))
        }))
}

fn uses_modes(purpose: Purpose) -> bool {
    purpose.answers_are_modes()
        || matches!(
            purpose,
            Purpose::Modes
                | Purpose::Room
                | Purpose::Dungeon
                | Purpose::RemoveCounterKind
                | Purpose::AddCounterKind
                | Purpose::CreateTokenKind
                | Purpose::CardToCopy
                | Purpose::Form
                | Purpose::Door
                | Purpose::OneOf
                | Purpose::Anchor
                | Purpose::ReadAhead
                | Purpose::GuessManaValue
                | Purpose::Vote
                | Purpose::IgnoreDie
                | Purpose::AdjustDie
                | Purpose::DieDirection
                | Purpose::RerollDice
                | Purpose::ChooseSticker
                | Purpose::RerollStoredDice
                | Purpose::NamePosition
                | Purpose::ChooseLetter
                | Purpose::ExchangeDie
                | Purpose::ExchangeBaseStat
                | Purpose::Sector
        )
}
