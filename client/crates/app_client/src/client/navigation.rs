//! The one keyboard focus of the client: the thing focus is on, whether a flat-layer control or
//! a table object, kept across a relayout, a prompt that opens and a sheet or menu drawn over
//! the table.
//!
//! The flat layer keeps a focus of its own (`Layer::focused`), which text fields, sliders, Tab
//! and Return read. The focus here is the one the navigation keys move. It is copied into the
//! layer while its highlight shows: a flat control's id is given to `Layer::focus`, and a table
//! object takes the layer's focus away and is drawn with `StateBits::FOCUSED`. While the
//! highlight is hidden, as it is after the mouse moves or a finger touches the screen, the focus
//! is still kept and moved, but nothing is drawn and the layer's focus is left alone. A focus
//! the layer takes by itself (Tab, a press on a field) becomes this focus.
//!
//! Each frame, after it is built, the client checks that the focused thing is still drawn,
//! and whether a sheet or menu has opened or closed or a prompt's choices are drawn for the
//! first time. When focus must move, it moves in `Client::prepare`, before the next frame: to
//! the nearest remaining target of the same group, else to the main action button, or to the
//! sheet's or the prompt's first control. Only then is the list of targets
//! (`kit_scene::targets::focus_targets`) built, into a buffer kept here, so that a frame
//! allocates nothing for the focus.

use crate::command::Cursor;
use app_screens::screens::Sheet;
use game_hud::hud::counts::life_side;
use game_hud::prompts::bar;
use game_play::play::Focused;
use game_table::table::{PILE_IDS, PILE_SLOTS};
use glam::Vec2;
use kit_base::geometry::Rect;
use kit_frame::frame::{ABILITY_IDS, ElementId, Frame, Place, REVEALED_FACE, Role, Wake};
use kit_scene::focus_search;
use kit_scene::hit::{bounds, corner_bounds, uncovered, visible_bounds};
use kit_scene::targets::{Group, Listing, Scope, Target, focus_targets_into};
use kit_ui::input::{Pointer, PointerKind, PointerPhase};
use vellum_protocol::DecisionId;
use vellum_protocol::protocol::{ObjectId, Side};
use vellum_protocol::script::Subject;

use super::Client;
use super::input::TableScene;

/// The thing keyboard focus is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Focus {
    /// Its element id, which stays the same when the screen is laid out again.
    pub id: ElementId,
    /// The flat layer, or the table zone of a scene object. A card that moves to another zone
    /// is a different target.
    pub place: Place,
    /// Where it was last drawn, in logical points, from which focus moves to the nearest
    /// target when it is gone.
    pub rect: Rect,
    /// A point inside it where a press reaches it, in logical points: where Confirm presses it
    /// and where the hover readers look while the highlight shows (`Client::pointer_position`).
    pub press: Vec2,
    /// Its group, when it was found in a list of targets.
    pub group: Option<Group>,
}

impl Focus {
    fn of(target: &Target) -> Self {
        Self {
            id: target.id,
            place: target.place,
            rect: target.rect,
            press: target.press,
            group: Some(target.group),
        }
    }
}

/// The focus state the client keeps between frames.
#[derive(Default)]
pub(super) struct Navigation {
    focus: Option<Focus>,
    /// Whether the focus highlight shows.
    shown: bool,
    /// The sheet open over the screen, as of the last frame: the feature's sheet, which may take
    /// the screen's place, and the modal sheet or menu focus is kept inside (`Scope::Within`).
    sheet: (Option<Sheet>, Option<ElementId>),
    /// The focus from before that sheet or menu opened, given back when it closes.
    saved: Option<Focus>,
    /// The decision whose prompt was open at the last frame.
    decision: Option<DecisionId>,
    /// A prompt that has opened whose first choice focus has not yet moved to, because its
    /// choices are not drawn until the table settles.
    prompt_pending: Option<DecisionId>,
    /// Whether a sheet or menu has opened whose first control focus has not yet moved to,
    /// because none was drawn where a press reaches it, as while the sheet comes in.
    sheet_pending: bool,
    /// The layer's focus as this state last saw or set it, so that a change made by the layer
    /// itself is noticed.
    layer_seen: Option<ElementId>,
    /// The table target last given to the table to draw as focused.
    drawn: Option<Focused>,
    /// The player the focused button named when the screen was last built for it.
    named: Option<Side>,
    /// Whether focus must move before the next frame (`settle_navigation`).
    due: bool,
    /// The targets of the latest frame in the scope `listed` names, if it names one.
    targets: Vec<Target>,
    /// The buffers each listing measures in, kept between listings.
    listing: Listing,
    listed: Option<Scope>,
    /// The last navigation or controller event the client was handed (`nav_input`).
    pub(super) carried: Option<kit_ui::input::Input>,
    /// The right stick's travel toward the next group of a line of cards, in groups
    /// (`Client::scroll_stick`).
    pub(super) stick: f32,
}

impl Navigation {
    /// Shows the focus highlight. Returns whether it was hidden.
    pub(super) fn show(&mut self) -> bool {
        !std::mem::replace(&mut self.shown, true)
    }

    /// Hides the focus highlight, keeping the focus. Returns whether it was shown.
    pub(super) fn hide(&mut self) -> bool {
        std::mem::replace(&mut self.shown, false)
    }

    /// The points tested for a press by listings since the last call, as a work count.
    pub(super) fn take_probes(&mut self) -> u32 {
        u32::try_from(self.listing.take_probes()).unwrap_or(u32::MAX)
    }

    /// The targets of `frame` in `scope`, listed once a frame, with the table's objects
    /// grouped and merged as `scene` says (`TableScene::focus_target`).
    fn targets(&mut self, frame: &Frame, scope: Scope, scene: &TableScene) -> &[Target] {
        if self.listed != Some(scope) {
            let table = |element: &kit_frame::frame::Resolved| scene.focus_target(element);
            focus_targets_into(frame, scope, &table, &mut self.targets, &mut self.listing);
            self.listed = Some(scope);
        }
        &self.targets
    }
}

impl Client {
    /// The thing keyboard focus is on, if any.
    #[must_use]
    pub fn focus(&self) -> Option<Focus> {
        self.features.navigation.focus
    }

    /// The targets the navigation keys move among in the latest frame
    /// (`kit_scene::targets::focus_targets`), listed afresh.
    #[must_use]
    pub fn focus_targets(&self) -> Vec<Target> {
        let mut targets = Vec::new();
        self.focus_targets_into(&mut targets, &mut Listing::default());
        targets
    }

    /// [`Self::focus_targets`], written into `targets` using `listing`'s reusable buffers.
    pub fn focus_targets_into(&self, targets: &mut Vec<Target>, listing: &mut Listing) {
        let scope = Scope::of(&self.layer, self.features.layer_open);
        let scene = focus_scene(&self.show, &self.features);
        kit_scene::targets::focus_targets_into(
            &self.frame,
            scope,
            &|element| scene.focus_target(element),
            targets,
            listing,
        );
    }

    pub fn initial_focus_target(&self, targets: &[Target]) -> Option<usize> {
        initial_target(targets, &self.layer, &self.features.prompts)
    }

    /// Whether the focus highlight shows.
    #[must_use]
    pub fn focus_shown(&self) -> bool {
        self.features.navigation.shown
    }

    /// Puts keyboard focus on the element `id` drawn in `place` in the latest frame, as a
    /// navigation key does. Does nothing if the latest frame does not draw it.
    pub fn set_focus(&mut self, id: ElementId, place: Place) {
        let Some(element) =
            (self.frame.resolved.iter()).find(|element| element.id == id && element.place == place)
        else {
            return;
        };
        let rect = visible_bounds(element).unwrap_or_else(|| bounds(element));
        // An element the list of targets leaves out is pressed where the probe driver presses
        // it: at the centre of its largest uncovered rectangle.
        let index = (self.frame.resolved.iter())
            .position(|element| element.id == id && element.place == place)
            .and_then(|index| u32::try_from(index).ok());
        let free = index.and_then(|index| uncovered(&self.frame, index));
        let press = free.unwrap_or(rect).centre();
        let scope = Scope::of(&self.layer, self.features.layer_open);
        let scene = focus_scene(&self.show, &self.features);
        self.features.navigation.listed = None;
        let listed = (self
            .features
            .navigation
            .targets(&self.frame, scope, &scene)
            .iter())
        .find(|target| target.id == id && target.place == place);
        self.features.navigation.focus = Some(Focus {
            id,
            place,
            rect,
            press: listed.map_or(press, |target| target.press),
            group: listed.map(|target| target.group),
        });
        self.mirror_focus();
    }

    /// Shows the focus highlight where focus is, as the next navigation event does.
    pub fn show_focus(&mut self) {
        if self.features.navigation.show() {
            self.mirror_focus();
        }
    }

    /// Hides the focus highlight, as moving the mouse or touching the screen does. Focus stays
    /// where it is, to be shown again by the next navigation event.
    pub fn hide_focus(&mut self) {
        if self.features.navigation.hide() {
            self.mirror_focus();
        }
    }

    /// Takes a pointer event, first hiding the focus highlight when the mouse moved or a
    /// finger or pen touched the screen.
    pub(super) fn point_hiding_focus(&mut self, pointer: Pointer) {
        let menu = self.menu_location().is_some();
        if menu
            && pointer.kind == PointerKind::Mouse
            && pointer.phase == PointerPhase::Move
            && self.mouse() == Some(pointer.position)
        {
            return;
        }
        let moved = match pointer.kind {
            PointerKind::Mouse => matches!(pointer.phase, PointerPhase::Move | PointerPhase::Down),
            PointerKind::Touch | PointerKind::Pen => pointer.phase == PointerPhase::Down,
        };
        if moved || (menu && pointer.phase == PointerPhase::Wheel) {
            if menu {
                self.cancel_menu_press();
            }
            self.hide_focus();
        }
        if menu && let Some(state) = &mut self.features.menu {
            state.pointer = match pointer.phase {
                PointerPhase::Leave | PointerPhase::Cancel => None,
                PointerPhase::Up if pointer.kind != PointerKind::Mouse => None,
                _ => Some(pointer.position),
            };
        }
        if pointer.kind == PointerKind::Mouse {
            let over_field = !matches!(pointer.phase, PointerPhase::Leave | PointerPhase::Cancel)
                && self
                    .layer
                    .field_at(pointer.position, self.features.layer_open);
            self.follow_cursor(if over_field {
                Cursor::Text
            } else {
                Cursor::Default
            });
        }
        self.point(pointer);
    }

    /// Notes, once a frame and after the frame is built, what has changed for the focus: a focus
    /// the layer took by itself is adopted, and the focused thing's rectangle is updated. When a
    /// sheet or menu has opened or closed, a prompt's choices are drawn for the first time, or
    /// the focused thing is no longer drawn, focus must move, which needs the list of targets;
    /// that is done in `settle_navigation`, before the next frame, so that this frame allocates
    /// nothing.
    ///
    /// While the screen is `moving` (an element comes in, goes out or slides), focus waits:
    /// what is coming in cannot be pressed yet, so it is not listed as a target.
    pub(super) fn update_navigation(&mut self, moving: bool) {
        // A host that does not call `prepare` settles a frame late.
        self.settle_navigation();
        let open = self.features.layer_open;
        let menu = self.menu_location().is_some();
        let nav = &mut self.features.navigation;
        // The game menu is a menu location over the game, which the menu's navigation focuses.
        // Save the game's focus when it first shows, as a sheet does, so that closing it gives
        // the focus back.
        if menu && self.features.screen == super::Screen::Game && nav.sheet == (None, None) {
            nav.saved = nav.focus;
            nav.sheet = (self.features.sheet, None);
        }
        // A focus the layer took by itself, from Tab or a press on a field.
        let layer_focus = self.layer.focused();
        if layer_focus != nav.layer_seen {
            nav.layer_seen = layer_focus;
            if let Some(id) = layer_focus
                && nav
                    .focus
                    .is_none_or(|focus| focus.id != id || focus.place != Place::Layer)
            {
                nav.focus = Some(Focus {
                    id,
                    place: Place::Layer,
                    rect: Rect::default(),
                    press: Vec2::ZERO,
                    group: None,
                });
            }
        }
        let mut lost = false;
        if let Some(focus) = &mut nav.focus {
            match (self.frame.resolved.iter().enumerate())
                .find(|(_, element)| element.id == focus.id && element.place == focus.place)
            {
                Some((index, element)) => {
                    // A hand card the pointer holds up, as it does the focused card while the
                    // highlight shows, is measured where it rests in the fan, as the list of
                    // targets measures it: a press point that rose with the card would leave
                    // the part of the fan that holds it up, and the card would fall and rise
                    // again every frame.
                    let resting = (self.frame.lifted.iter())
                        .find(|lifted| lifted.element as usize == index)
                        .map(|lifted| corner_bounds(lifted.corners));
                    let rect = resting
                        .or_else(|| visible_bounds(element))
                        .unwrap_or_else(|| bounds(element));
                    focus.press = moved_with(focus.press, focus.rect, rect);
                    focus.rect = rect;
                }
                None => lost = true,
            }
        }
        // The menu already restored its scoped focus in the retained layer.
        // The table's saved focus must not override it as a sheet closes.
        if menu {
            if layer_focus.is_none() {
                nav.focus = None;
            }
            return;
        }
        let decision = self.features.prompts.decision();
        if decision != nav.decision {
            nav.decision = decision;
            nav.prompt_pending = decision;
        }
        let sheet = (self.features.sheet, sheet_of(Scope::of(&self.layer, open)));
        // A prompt's choices are drawn once the table has settled, and a sheet over the table
        // keeps the focus until it closes.
        let closed = sheet == (None, None);
        let prompt = nav.prompt_pending.is_some() && open && closed;
        let first = nav.sheet_pending && !closed;
        let moved = lost || sheet != nav.sheet || prompt;
        if !moving && (moved || first) {
            nav.due = true;
            // Nothing drawn changes while the highlight is hidden, so the move can wait for
            // whatever brings the next frame. Looking again for a sheet's first control waits
            // too, so that a sheet with none does not keep the client drawing.
            if nav.shown && moved {
                self.wake = Wake::Now;
            }
        }
    }

    /// Moves the focus where the last frame calls for (`update_navigation`), listing that
    /// frame's targets once. Called by `prepare`, before the next frame.
    pub(super) fn settle_navigation(&mut self) {
        if !std::mem::take(&mut self.features.navigation.due) {
            return;
        }
        let open = self.features.layer_open;
        let scene = focus_scene(&self.show, &self.features);
        let nav = &mut self.features.navigation;
        nav.listed = None;
        let before = nav.focus;
        let scope = Scope::of(&self.layer, open);
        let sheet = (self.features.sheet, sheet_of(scope));
        if sheet != nav.sheet {
            // A sheet that replaces another keeps the focus saved from before the first.
            if nav.sheet == (None, None) {
                nav.saved = nav.focus;
            }
            nav.sheet = sheet;
            nav.sheet_pending = sheet != (None, None);
            if !nav.sheet_pending {
                nav.focus = nav.saved.take();
            }
        }
        if nav.sheet_pending {
            // Until the sheet is drawn, the list holds the table's targets, which are not
            // the sheet's first control, so only a target inside a sheet is taken, and the
            // focus stays where it was until there is one. Only a list made inside a sheet's
            // layer holds such a target (`Group::Sheet`), so while the layer draws none the
            // table is not listed: a sheet that the table shows without a layer of its own
            // kept the focus pending, and every frame listed every object on the table.
            let first = match scope {
                Scope::Screen => None,
                Scope::Within(_) => (nav.targets(&self.frame, scope, &scene).iter())
                    .find(|target| target.group == Group::Sheet)
                    .map(Focus::of),
            };
            nav.sheet_pending = first.is_none();
            if first.is_some() {
                nav.focus = first;
            }
        }
        if nav.prompt_pending.is_some() && open && sheet == (None, None) {
            nav.prompt_pending = None;
            let targets = nav.targets(&self.frame, scope, &scene);
            let first = damage_choices(&self.features.prompts, &self.layer)
                .and_then(|choices| choices.step(targets, None, true))
                .or_else(|| first_choice(&self.frame, targets));
            if let Some(first) = first {
                nav.focus = Some(Focus::of(&targets[first]));
            }
        }
        if let Some(focus) = nav.focus
            && !(self.frame.resolved.iter())
                .any(|element| element.id == focus.id && element.place == focus.place)
        {
            let targets = nav.targets(&self.frame, scope, &scene);
            let primary = primary_button(&self.layer, &self.features.prompts);
            nav.focus =
                replacement(targets, &focus, primary).map(|index| Focus::of(&targets[index]));
        }
        if nav.focus.map(|focus| (focus.id, focus.place))
            != before.map(|focus| (focus.id, focus.place))
        {
            self.mirror_focus();
        }
    }

    /// Moves the focus to the target of the latest frame that `pick` chooses from the list of
    /// targets and the focused one (`kit_scene::focus_search`), and shows the highlight. With
    /// nothing focused `pick` is given `None`; when it chooses nothing a move key starts the
    /// focus on the first pressable hand card, else the main action button, if `start`.
    /// Returns whether the focus is now on something and shown.
    pub(super) fn focus_by(
        &mut self,
        start: bool,
        pick: impl FnOnce(&[Target], Option<&Target>) -> Option<usize>,
    ) -> bool {
        let open = self.features.layer_open;
        let scope = Scope::of(&self.layer, open);
        let scene = focus_scene(&self.show, &self.features);
        let nav = &mut self.features.navigation;
        // The list may be from an older frame.
        nav.listed = None;
        let focus = nav.focus;
        let targets = nav.targets(&self.frame, scope, &scene);
        let listed = focus.and_then(|focus| {
            (targets.iter()).find(|target| target.id == focus.id && target.place == focus.place)
        });
        // A focus the list does not hold, such as a control the layer focused by itself, is
        // moved from where it was drawn.
        let from = listed.copied().or_else(|| {
            focus.map(|focus| Target {
                id: focus.id,
                place: focus.place,
                index: u32::MAX,
                rect: focus.rect,
                press: focus.press,
                group: focus.group.unwrap_or(match scope {
                    Scope::Screen => Group::Edge,
                    Scope::Within(_) => Group::Sheet,
                }),
                interactive: true,
            })
        });
        let mut chosen = pick(targets, from.as_ref());
        if chosen.is_none() && start && focus.is_none() {
            chosen = initial_target(targets, &self.layer, &self.features.prompts);
        }
        let Some(index) = chosen else {
            return false;
        };
        nav.focus = Some(Focus::of(&targets[index]));
        nav.shown = true;
        self.mirror_focus();
        true
    }

    /// Copies the focus into the flat layer and the table while the highlight shows, and takes
    /// the table's focus away while it is hidden. The flat layer draws its focus ring only while
    /// the highlight shows.
    fn mirror_focus(&mut self) {
        let nav = &mut self.features.navigation;
        if self.layer.show_focus(nav.shown) {
            self.wake = Wake::Now;
        }
        let mut drawn = None;
        if nav.shown
            && let Some(focus) = nav.focus
        {
            let layer = (focus.place == Place::Layer).then_some(focus.id);
            if self.layer.focused() != layer {
                self.layer.focus(layer);
                self.wake = Wake::Now;
            }
            nav.layer_seen = layer;
            drawn = focused_of(&self.frame, focus);
            // The focus has taken over from the mouse, so the tooltip the mouse opened closes
            // with it. It would otherwise stay over the card or button the focus moved to.
            self.layer.hover_target(None, None);
        }
        if drawn != nav.drawn {
            nav.drawn = drawn;
            self.show.set_focused(drawn);
            self.wake = Wake::Now;
        }
        self.follow_focus();
        self.reveal_focus();
        self.ring_named_badge();
    }

    /// A phone's pager badge is part of the screen, so the screen is built again when the focus
    /// comes to or leaves a button that names a player.
    fn ring_named_badge(&mut self) {
        if self.show.table().layout().pager.is_none() {
            return;
        }
        let named = self.named_by_focus();
        if named != self.features.navigation.named {
            self.features.navigation.named = named;
            self.show_screen();
            self.wake = Wake::Now;
        }
    }
}

/// The table as the list of focus targets reads it, borrowing only the client's show, so that
/// the focus state can change while it is held.
fn focus_scene<'a>(
    show: &'a game_play::play::Show,
    features: &super::features::Features,
) -> TableScene<'a> {
    TableScene {
        table: show.table(),
        view: show.shown().map(|update| &update.view),
        screen: features.screen,
        sheet: features.sheet.is_some(),
        opening: features.opening.shown,
    }
}

/// The table group of the viewer's hand, where a move key starts the focus.
const HAND: Group = Group::Table(1);

/// The target a move key reaches with nothing focused.
fn initial_target(
    targets: &[Target],
    layer: &kit_ui::layout::Layer,
    prompts: &game_hud::prompts::router::Router,
) -> Option<usize> {
    let is_primary = primary_button(layer, prompts);
    let primary = targets.iter().find(|target| is_primary(target));
    focus_search::initial(
        targets,
        HAND,
        |target| target.interactive,
        primary.map(|target| target.id),
    )
}

/// Whether a target is the open prompt's main action button: the one whose press is that of
/// the prompt's primary button.
fn primary_button(
    layer: &kit_ui::layout::Layer,
    prompts: &game_hud::prompts::router::Router,
) -> impl Fn(&Target) -> bool + use<> {
    let primary = (prompts.current())
        .and_then(game_hud::prompts::forward_button)
        .map(|button| button.id);
    // The ids are found in one walk of the screen, since a caller may ask of every target.
    let ids = primary.map_or_else(Vec::new, |primary| {
        layer.ids_pressing(|action| {
            action
                .downcast_ref::<bar::Message>()
                .is_some_and(|message| *message == bar::Message::Button(primary))
        })
    });
    move |target: &Target| ids.contains(&target.id)
}

/// Where the press point `press` of a thing drawn in `from` is once it is drawn in `to`: at the
/// same place relative to its box, so that a card that slides or grows keeps its press point on
/// it with no new search for its uncovered part. A box first seen, as that of a focus the layer
/// took by itself, is pressed at its centre.
fn moved_with(press: Vec2, from: Rect, to: Rect) -> Vec2 {
    if from.width <= 0.0 || from.height <= 0.0 {
        return to.centre();
    }
    let along = (press - Vec2::new(from.x, from.y)) / Vec2::new(from.width, from.height);
    Vec2::new(to.x, to.y) + along * Vec2::new(to.width, to.height)
}

/// The sheet or menu `scope` keeps to, if any.
fn sheet_of(scope: Scope) -> Option<ElementId> {
    match scope {
        Scope::Screen => None,
        Scope::Within(id) => Some(id),
    }
}

/// A damage choice can span both battlefields, the stack and buttons for absent cards.
/// Keep the prompt's order across those focus groups without changing spatial navigation.
struct DamageChoices {
    cards: Vec<ObjectId>,
    buttons: Vec<ElementId>,
}

impl super::Client {
    /// While a priority's prompt is open, each drawn button of it, and whether it answers with
    /// an option. The choice a player opens among a card's ways is a prompt of its own.
    pub(crate) fn priority_buttons(&self) -> Vec<(ElementId, bool)> {
        let priority = (self.features.prompts.answerable_prompt())
            .is_some_and(|prompt| prompt.is(vellum_protocol::prompt::Purpose::Priority));
        if !priority {
            return Vec::new();
        }
        let pressing = |option: bool| {
            let ids = self.layer.ids_pressing(|action| {
                matches!(
                    action.downcast_ref::<bar::Message>(),
                    Some(bar::Message::Button(id))
                        if matches!(id, vellum_protocol::prompt::ButtonId::Option { .. }) == option
                )
            });
            ids.into_iter().map(move |id| (id, option))
        };
        pressing(false).chain(pressing(true)).collect()
    }
}

fn damage_choices(
    prompts: &game_hud::prompts::router::Router,
    layer: &kit_ui::layout::Layer,
) -> Option<DamageChoices> {
    let prompt = prompts.answerable_prompt()?;
    if !prompt.is(vellum_protocol::prompt::Purpose::DamageSource) {
        return None;
    }
    let cards = prompt
        .marks
        .iter()
        .filter_map(|marked| match marked.on {
            Subject::Object { slot } if marked.mark == vellum_protocol::script::Mark::Eligible => {
                Some(slot)
            }
            _ => None,
        })
        .collect();
    let buttons = layer.ids_pressing(|action| {
        matches!(
            action.downcast_ref::<bar::Message>(),
            Some(bar::Message::Button(
                vellum_protocol::prompt::ButtonId::Option { .. }
            ))
        )
    });
    Some(DamageChoices { cards, buttons })
}

impl DamageChoices {
    fn step(&self, targets: &[Target], from: Option<&Target>, forward: bool) -> Option<usize> {
        let cards = self.cards.iter().filter_map(|slot| {
            targets
                .iter()
                .position(|target| target.place != Place::Layer && target.id.0 == u32::from(slot.0))
        });
        let buttons = self.buttons.iter().filter_map(|id| {
            targets
                .iter()
                .position(|target| target.place == Place::Layer && target.id == *id)
        });
        let choices: Vec<_> = cards.chain(buttons).collect();
        let current = from.and_then(|from| {
            choices.iter().position(|&index| {
                targets[index].id == from.id && targets[index].place == from.place
            })
        });
        let n = choices.len();
        match (forward, current) {
            (true, Some(i)) => choices.get((i + 1) % n),
            (false, Some(i)) => choices.get((i + n - 1) % n),
            (true, None) => choices.first(),
            (false, None) => choices.last(),
        }
        .copied()
    }
}

impl Client {
    pub(super) fn step_damage_source(&mut self, forward: bool) -> bool {
        let Some(choices) = damage_choices(&self.features.prompts, &self.layer) else {
            return false;
        };
        self.focus_by(false, |targets, from| choices.step(targets, from, forward))
    }
}

/// The index of the target focus moves to when a prompt opens: its first marked card (one a
/// choice of the prompt can take, drawn `ELIGIBLE`), else its first button or other control,
/// that is the first flat control inside an element named `prompt`, as every prompt's holder
/// is named.
fn first_choice(frame: &Frame, targets: &[Target]) -> Option<usize> {
    use kit_frame::frame::StateBits;
    let marked = |target: &Target| {
        target.place != Place::Layer
            && frame.resolved[target.index as usize]
                .state
                .has(StateBits::ELIGIBLE)
    };
    let in_prompt = |target: &Target| {
        let mut index = target.index as usize;
        loop {
            let element = &frame.resolved[index];
            if frame.name(element.name) == game_hud::prompts::bar::NAME {
                return true;
            }
            let parent = element.parent as usize;
            if parent == index || parent >= frame.resolved.len() {
                return false;
            }
            index = parent;
        }
    };
    (targets.iter().position(marked)).or_else(|| {
        (targets.iter()).position(|target| target.place == Place::Layer && in_prompt(target))
    })
}

/// The index of the target focus moves to when `lost` is no longer drawn: the target of the
/// same group nearest to where `lost` was (`focus_search::replace`), else the target `primary`
/// accepts (the main action button), else none.
fn replacement(
    targets: &[Target],
    lost: &Focus,
    primary: impl Fn(&Target) -> bool,
) -> Option<usize> {
    let rect = lost.rect;
    let group = lost
        .group
        .or((lost.place == Place::Layer).then_some(Group::Edge));
    group
        .and_then(|group| {
            let lost = Target {
                id: lost.id,
                place: lost.place,
                index: u32::MAX,
                rect,
                press: rect.centre(),
                group,
                interactive: true,
            };
            focus_search::replace(targets, &lost)
        })
        .or_else(|| targets.iter().position(primary))
}

/// The table target a focused element stands for, so that the table or orb can draw its focus
/// highlight: a card's element id is its slot, a stack ability's is `ability_element` of its
/// number, a pile's is `PILE_IDS` plus its slot index, and a player's life total is a `Role::Player`
/// element in the flat layer.
fn focused_of(frame: &Frame, focus: Focus) -> Option<Focused> {
    if focus.place == Place::Layer {
        let element = (frame.resolved.iter())
            .find(|element| element.id == focus.id && element.role == Role::Player)?;
        let player = life_side(frame.name(element.name))?;
        return Some(Focused::Subject(Subject::Player { player }));
    }
    if focus.id.0 < ABILITY_IDS {
        u16::try_from(focus.id.0).ok().map(|slot| {
            Focused::Subject(Subject::Object {
                slot: ObjectId(slot),
            })
        })
    } else if focus.id.0 < REVEALED_FACE {
        Some(Focused::Subject(Subject::Ability {
            id: focus.id.0 - ABILITY_IDS,
        }))
    } else {
        focus
            .id
            .0
            .checked_sub(PILE_IDS)
            .map(|index| index as usize)
            .filter(|&index| index < PILE_SLOTS)
            .map(Focused::Pile)
    }
}
