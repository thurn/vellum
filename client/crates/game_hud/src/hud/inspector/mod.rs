//! The card inspector and the refusal currently shown under it.

use game_table::table::Place;
use game_table::words::Words;
use game_table::{faces::FaceList, profiles::Profile};
use kit_frame::frame::{Anchor, ElementId, Frame, FrameBuilder, Role, StateBits};
use kit_scene::{Context, Feature, StateUpdate};
use kit_ui::element::{Element, FloatId, floats};
use kit_ui::input::{FaceId, Rect};
use kit_ui::layout::{FloatLook, Layer};
use std::convert::Infallible;
use vellum_protocol::DecisionId;
use vellum_protocol::prompt::{PromptView, Purpose};
use vellum_protocol::protocol::{
    Facing, ObjectId, PlayerView, RefusalView, Refused, Side, ZoneName,
};

mod colors;
mod doors;
mod face;
mod lights;
mod marked;
mod note;
mod other;
mod permission;
mod place;
mod station;
mod view;
use place::{finger_areas, place_inspector_corner, uncovered_corner};
pub use view::*;

/// The inspector’s last layout and any card the player pinned.
#[derive(Debug, Default)]
pub struct Inspector {
    /// The card it shows, as it was last laid out.
    shown: Option<Inspected>,
    /// The life orb whose protection tip is shown.
    player: Option<Side>,
    /// The card the pointer was over when it last looked, which it may not read.
    judged: Option<ObjectId>,
    /// The card a finger tapped or held on to show it whole, until the next touch
    /// (`Client::card_tapped`). It is shown in place of the card under the pointer.
    pinned: Option<ObjectId>,
    /// The view or prompt changed since it was last laid out.
    due: bool,
    /// The click the open decision last refused, whose reason the inspector shows
    /// (`refusal`).
    refusal: Option<Refusal>,
    /// When the refusal's word under the permanent that forbade the click goes, while it shows.
    notice_until: Option<u64>,
    /// The boxes of the controls the inspected card's inspector keeps clear of
    /// (`Inspected::controls`), gathered again on every frame into the same buffer, so that a
    /// still frame allocates nothing.
    controls: Vec<Rect>,
    /// Those of `controls` that take a press, which the inspector never hides.
    buttons: Vec<Rect>,
    /// The headings of the chooser the open prompt holds up, which the back face beside a
    /// card in its row covers whole or not at all.
    headings: [Option<Rect>; 2],
}

/// Changes to which card the inspector reads.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Invalidate,
    Pin(Option<ObjectId>),
    Refused(DecisionId, Refused),
}

pub enum Inputs<'a> {
    Card(Box<CardInputs<'a>>),
    Refusal(&'a Words),
}

#[derive(PartialEq)]
pub enum ViewKey {
    Card(Box<CardKey>),
    Refusal,
}

impl Feature for Inspector {
    const SOURCE: &'static str = file!();

    type State = Self;
    type Message = Message;
    type Inputs<'a> = Inputs<'a>;
    type ViewKey = ViewKey;
    type Command = Infallible;
    type Request = Infallible;

    fn update(
        state: &mut Self,
        message: &Message,
        _: &mut Context<'_, Infallible, Infallible>,
    ) -> bool {
        match message {
            Message::Invalidate => state.due = true,
            Message::Pin(slot) if *slot != state.pinned => {
                state.pinned = *slot;
                state.due = true;
            }
            Message::Pin(_) => return false,
            Message::Refused(decision, refused) => {
                state.refusal = Some(Refusal {
                    decision: *decision,
                    refused: refused.clone(),
                    said: true,
                    before_hover_refresh: true,
                    notice_until: None,
                    notice_done: false,
                });
                state.due = true;
            }
        }
        true
    }

    fn view_key(_: &Self, input: &Inputs<'_>) -> ViewKey {
        match input {
            Inputs::Card(card) => ViewKey::Card(Box::new(card.key())),
            Inputs::Refusal(_) => ViewKey::Refusal,
        }
    }

    fn view(_: &Self, input: Inputs<'_>) -> Element {
        match input {
            Inputs::Card(card) => view::inspector(&card),
            Inputs::Refusal(words) => view::notice(words),
        }
    }
}

impl super::FloatFeature for Inspector {
    fn floats() -> impl Iterator<Item = FloatId> {
        [floats::INSPECTOR, floats::REFUSAL].into_iter()
    }
}

/// The most times a panel taller than the window is laid out again to make it fit: a shrink of
/// its face or two, and then steps of its width.
const MOST_FITS: usize = 32;

/// Lays the panel out again until it is no taller than `height`, as a taller one fits in no
/// slot.
fn fit_window(layer: &mut Layer, inputs: &mut CardInputs<'_>, height: f32) {
    for _ in 0..MOST_FITS {
        let Some(size) = layer.float_size(floats::INSPECTOR) else {
            break;
        };
        if !inputs.fit_height(size.y, height) {
            break;
        }
        layer.float(floats::INSPECTOR, Some(view::inspector(inputs)));
    }
}

/// Extra lines under the face can make the panel taller than estimated.
/// Measure again after a width change because the lines can wrap differently.
fn fit_measured_height(layer: &mut Layer, inputs: &mut CardInputs<'_>, controls: &[Rect]) {
    for _ in 0..4 {
        let Some(size) = layer.float_size(floats::INSPECTOR) else {
            break;
        };
        let corner = inputs.corner();
        let rect = Rect {
            x: corner.x,
            y: corner.y,
            width: size.x,
            height: size.y,
        };
        if !inputs.overlaps_clear(rect, controls) && !inputs.overflows_area(rect) {
            break;
        }
        let prev = inputs.place();
        if !inputs.replace_for_height(size.y, controls) {
            break;
        }
        let next = inputs.place();
        if next.panel_width.to_bits() != prev.panel_width.to_bits() || next.on_left != prev.on_left
        {
            layer.float(floats::INSPECTOR, Some(view::inspector(inputs)));
        }
    }
}

/// Places the inspector float inside `area` and, when a tall panel still covers a control on a
/// narrow phone, shrinks it to fit above or below those controls and places it again.
fn fit_to_controls(
    layer: &mut Layer,
    inputs: &mut CardInputs<'_>,
    area: Rect,
    controls: &[Rect],
    min_room: f32,
) -> glam::Vec2 {
    let mut corner = place_inspector_corner(
        inputs.corner(),
        layer.float_size(floats::INSPECTOR),
        area,
        inputs.log_toggle(),
        controls,
    );
    if let Some(size) = layer.float_size(floats::INSPECTOR) {
        let hit_control = |c: &Rect| {
            c.x < corner.x + size.x
                && c.right() > corner.x
                && c.y < corner.y + size.y
                && c.bottom() > corner.y
        };
        let room_above = controls
            .iter()
            .filter(|c| hit_control(c) && c.y > corner.y)
            .map(|c| (c.y - kit_base::tokens::space::S - corner.y).max(0.0))
            .reduce(f32::min);
        let top_controls_bottom = controls
            .iter()
            .filter(|c| hit_control(c) && c.y < area.y + area.height * 0.4) // scene-literals: 0.4 marks top-region controls (menu, toggle, phase).
            .map(|c| c.bottom())
            .reduce(f32::max);
        let room = match (room_above, top_controls_bottom) {
            (Some(above), _) if above >= min_room => Some(above),
            (_, Some(below)) => {
                let start = below + kit_base::tokens::space::S;
                let bottom_limit = controls
                    .iter()
                    .filter(|c| c.x < corner.x + size.x && c.right() > corner.x && c.y > start)
                    .map(|c| c.y - kit_base::tokens::space::S)
                    .reduce(f32::min)
                    .unwrap_or_else(|| area.bottom());
                Some((bottom_limit - start).max(0.0))
            }
            (Some(above), None) => Some(above),
            (None, None) => None,
        };
        if let Some(room) = room
            && room < size.y
        {
            fit_window(layer, inputs, room);
            corner = place_inspector_corner(
                inputs.corner(),
                layer.float_size(floats::INSPECTOR),
                area,
                inputs.log_toggle(),
                controls,
            );
        }
    }
    corner
}

/// Moves the inspector from `corner` so that it hides none of `buttons`, narrowing it where no
/// place is wide enough. Where even the narrowest hides one, it stays as it was.
fn clear_of_buttons(
    layer: &mut Layer,
    inputs: &mut CardInputs<'_>,
    area: Rect,
    buttons: &[Rect],
    corner: glam::Vec2,
    finger: Option<(glam::Vec2, f32)>,
) -> glam::Vec2 {
    let original = inputs.place;
    let mut fallback = None;
    let mut below = None;
    let areas = finger.map(|(at, side)| finger_areas(area, at, side));
    while let Some(size) = layer.float_size(floats::INSPECTOR) {
        if let Some((preferred, lower)) = areas {
            let fit = |region: Rect| {
                if size.x > region.width || size.y > region.height {
                    return None;
                }
                // Moving into a smaller region can put the panel over a button
                // that the original placement cleared.
                let at = place_inspector_corner(corner, Some(size), region, None, buttons);
                uncovered_corner(at, size, region, buttons)
            };
            if let Some(clear) = preferred.into_iter().find_map(fit) {
                return clear;
            }
            // A finger extends down the screen. Keep the widest fit below it
            // only if no readable width fits above or to either side.
            if below.is_none()
                && let Some(clear) = fit(lower)
            {
                below = Some((inputs.place, clear));
            }
        }
        if fallback.is_none()
            && let Some(clear) = uncovered_corner(corner, size, area, buttons)
        {
            if areas.is_none() {
                return clear;
            }
            fallback = Some((inputs.place, clear));
        }
        if !inputs.narrow() {
            break;
        }
        layer.float(floats::INSPECTOR, Some(view::inspector(inputs)));
    }
    let (place, clear) = below.or(fallback).unwrap_or((original, corner));
    if inputs.place != place {
        inputs.place = place;
        layer.float(floats::INSPECTOR, Some(view::inspector(inputs)));
    }
    clear
}

/// Uses the last frame's hovered card to update the inspector's float when needed.
pub struct Draw<'a> {
    pub layer: &'a mut Layer,
    pub frame: &'a Frame,
    pub faces: &'a FaceList,
    pub profile: Profile<'a>,
    pub view: Option<&'a PlayerView>,
    pub prompt: Option<&'a PromptView>,
    pub decision: Option<DecisionId>,
    pub hovered: Option<ObjectId>,
    /// The contact point while a long press keeps the card open.
    pub finger: Option<glam::Vec2>,
    pub protected_player: Option<Side>,
    pub until: Option<u64>,
    pub words: &'a Words,
}

impl StateUpdate<Inspector> for Draw<'_> {
    type Output = [Option<FaceId>; 2];

    fn apply(self, state: &mut Inspector) -> (bool, Self::Output) {
        state.observe(self.hovered, self.until);
        state.headings = self.prompt.map_or([None; 2], |prompt| {
            crate::prompts::chooser_headings(prompt, self.profile)
        });
        let mut inspected = self.view.and_then(|view| {
            state.inspected_now(self.frame, (view, self.faces), self.prompt, self.decision)
        });
        if let Some(inspected) = &mut inspected
            && inspected.permission_tip.is_none()
        {
            inspected.controls = gather_controls(
                (&mut state.controls, &mut state.buttons),
                self.frame,
                self.layer,
            );
        }
        let player = self.protected_player.filter(|_| inspected.is_none());
        let player_changed = state.player != player || (player.is_some() && state.due);
        state.player = player;
        if !state.refresh(inspected) && !player_changed {
            return (false, [None, None]);
        }
        if let Some(inspected) = state.shown().filter(|shown| shown.permission_tip.is_some()) {
            let back = permission::show(self.layer, self.profile, inspected, self.view, self.words);
            return (true, [back, None]);
        }
        if let Some((inspected, mut inputs)) =
            state.shown().zip(self.view).and_then(|(inspected, view)| {
                Some((
                    inspected,
                    CardInputs::new(
                        (inspected, &state.controls),
                        self.profile,
                        view,
                        self.faces,
                        self.words,
                    )?,
                ))
            })
        {
            // The lines under the face, such as the note on a private card, can reach further down
            // than the placement search allows for. The panel ends over a phone's home indicator.
            let mut area = inputs.area();
            let window = self.profile.window();
            let safe_bottom = window.size.height - window.safe_area.bottom;
            area.height = area.height.min(safe_bottom - area.y);
            if self.finger.is_some() {
                area = window.safe_rect();
            }
            let finger = self
                .finger
                .map(|at| (at, self.profile.data().checks.target_points));
            let other = inputs.other_face();
            self.layer
                .float(floats::INSPECTOR, Some(view::inspector(&inputs)));
            fit_measured_height(self.layer, &mut inputs, &state.controls);
            fit_window(self.layer, &mut inputs, area.height);
            let corner = fit_to_controls(
                self.layer,
                &mut inputs,
                area,
                &state.controls,
                self.profile.data().checks.target_points,
            );
            let corner = clear_of_buttons(
                self.layer,
                &mut inputs,
                area,
                &state.buttons,
                corner,
                finger,
            );
            // A focused hand card rises after this frame. The inspector's chosen screen
            // position must not follow the card over the log toggle as the hand animates.
            self.layer.set_float_look(
                floats::INSPECTOR,
                FloatLook {
                    point: corner,
                    ..FloatLook::default()
                },
            );
            (true, [Some(inspected.face), other])
        } else if let Some(side) = player {
            if let Some(view) = self.view {
                view::show_player_protection(self.layer, self.profile, side, view, self.words);
            }
            (true, [None, None])
        } else {
            self.layer.float(floats::INSPECTOR, None);
            (true, [None, None])
        }
    }
}

/// Shows the temporary refusal notice at the permanent causing the timing restriction.
pub struct RefusalNotice<'a> {
    pub layer: &'a mut Layer,
    pub anchor: Option<Anchor>,
    pub now: u64,
    pub words: &'a Words,
}

impl StateUpdate<Inspector> for RefusalNotice<'_> {
    type Output = Option<u64>;

    fn apply(self, state: &mut Inspector) -> (bool, Self::Output) {
        let until = state.refusal_until(self.anchor.is_some(), self.now);
        let shown = until.and(self.anchor);
        self.layer.float(
            floats::REFUSAL,
            shown
                .as_ref()
                .map(|_| Inspector::view(state, Inputs::Refusal(self.words))),
        );
        if let Some(anchor) = shown {
            self.layer
                .anchor_float(floats::REFUSAL, anchor, FloatLook::default());
        }
        (false, until)
    }
}

impl Inspector {
    fn observe(&mut self, hovered: Option<ObjectId>, until: Option<u64>) {
        self.judged = hovered;
        self.notice_until = until;
        if let Some(refusal) = &mut self.refusal
            && !std::mem::take(&mut refusal.before_hover_refresh)
            && refusal.said
            && hovered != Some(refusal.refused.slot)
        {
            refusal.said = false;
            self.due = true;
        }
    }

    /// Resolves the hand preview against the raised card the table just drew.
    pub fn place_back_face(
        &self,
        layer: &mut Layer,
        frame: &FrameBuilder<'_>,
        profile: Profile<'_>,
    ) {
        if let Some(inspected) = self.shown_back_face() {
            permission::place_back_face(
                layer,
                frame,
                profile,
                inspected,
                (&self.controls, &self.headings),
            );
        }
    }

    fn shown_back_face(&self) -> Option<&Inspected> {
        self.shown().filter(|shown| {
            shown
                .permission_tip
                .and_then(permission::PermissionTip::back_face)
                .is_some()
        })
    }

    #[must_use]
    pub fn shown(&self) -> Option<&Inspected> {
        self.shown.as_ref()
    }

    #[must_use]
    pub fn pinned(&self) -> bool {
        self.pinned.is_some()
    }

    #[must_use]
    pub fn pinned_slot(&self) -> Option<ObjectId> {
        self.pinned
    }

    #[must_use]
    pub fn needs_frame(&self, hovered: Option<ObjectId>) -> bool {
        self.due || self.judged != hovered
    }

    #[must_use]
    pub fn notice_until(&self) -> Option<u64> {
        self.notice_until
    }

    /// Returns whether the float needs updating after a change of inputs.
    fn refresh(&mut self, inspected: Option<Inspected>) -> bool {
        if self.shown == inspected && !self.due {
            return false;
        }
        self.due = false;
        let changed = self.shown.is_some() || inspected.is_some();
        self.shown = inspected;
        changed
    }

    fn refusal_of(&self, slot: ObjectId, decision: Option<DecisionId>) -> Option<&RefusalView> {
        let refusal = self.refusal.as_ref()?;
        (refusal.said && Some(refusal.decision) == decision && refusal.refused.slot == slot)
            .then_some(&refusal.refused.reason)
    }

    #[must_use]
    pub fn timing_permanent(&self, decision: DecisionId) -> Option<ObjectId> {
        let refusal = self
            .refusal
            .as_ref()
            .filter(|refusal| refusal.decision == decision)?;
        match refusal.refused.reason {
            RefusalView::Timing { by } => by,
            _ => None,
        }
    }

    /// Starts the refusal notice's timer once the permanent can be seen.
    fn refusal_until(&mut self, visible: bool, now: u64) -> Option<u64> {
        let refusal = self
            .refusal
            .as_mut()
            .filter(|refusal| visible && !refusal.notice_done)?;
        let until = *refusal.notice_until.get_or_insert(now + NOTICE);
        refusal.notice_done = now >= until;
        (!refusal.notice_done).then_some(until)
    }

    /// The card the inspector shows now, from the last frame: the card a finger asked to see
    /// (`Inspector::pinned`), or else the hovered card, at rest and not held, on the game screen
    /// with no sheet open, when it is one the web interface's `Controls`
    /// inspects. A card in the viewer's hand rises in the fan to be read instead, unless it is
    /// face down or its click was just refused; a finger, which raises no card, sees it whole. A
    /// commander, an exiled card or a revealed card in an opponent's hand row is read whole. An
    /// exiled card in the fan can show a permission tip beside its raised face. A
    /// face-down card shows its face only to a viewer who knows it, whose view names it. Any
    /// other viewer reads what everyone knows of it (`FaceList::face_down`).
    fn inspected_now(
        &self,
        frame: &Frame,
        (view, faces): (&PlayerView, &FaceList),
        prompt: Option<&PromptView>,
        decision: Option<DecisionId>,
    ) -> Option<Inspected> {
        let pinned = self.pinned;
        let slot = pinned.or(self.judged)?;
        let id = ElementId(u32::from(slot.0));
        let element = (frame.resolved.iter())
            .find(|element| element.role == Role::Card && element.id == id)?;
        // A shared-deck table (Dandân) keeps one library, graveyard and exile for both
        // players, whose cards have a pile's place and no side.
        let (zone, side) = match Place::in_frame(element.place)? {
            Place::Card { zone, side, .. } => (zone, Some(side)),
            Place::SharedPile(zone) => (zone, None),
            Place::Layer | Place::Revealed => return None,
        };
        let face_down = element.state.has(StateBits::FACE_DOWN);
        let refusal = self.refusal_of(slot, decision).cloned();
        let object = view.objects.iter().find(|object| object.slot == slot);
        let permission_tip = object
            .filter(|_| {
                zone == ZoneName::Hand
                    && side == Some(Side::YOU)
                    && pinned.is_none()
                    && refusal.is_none()
                    && !face_down
            })
            .and_then(|object| {
                permission::PermissionTip::of(object).or_else(|| {
                    other::of(object, faces)
                        .filter(|_| zone == ZoneName::Hand)
                        .map(|other| permission::PermissionTip::TransformsInto(other.face))
                })
            });
        let read = match zone {
            ZoneName::Battlefield | ZoneName::Stack => true,
            // Opponents' cards do not rise on hover, and only a sliver of one shows at the window's
            // edge. Show the face of a card the viewer knows, such as one in a hand that Telepathy
            // reveals, and any permission text together in the inspector.
            ZoneName::Hand if side != Some(Side::YOU) => {
                !face_down
                    && object.is_some_and(|object| {
                        object.zone == ZoneName::Command
                            || object.opponent_exile_player.is_some()
                            || object.zone == ZoneName::Hand && object.name.is_some()
                    })
            }
            ZoneName::Hand => {
                face_down || pinned.is_some() || refusal.is_some() || permission_tip.is_some()
            }
            ZoneName::Graveyard
            | ZoneName::Exile
            | ZoneName::Ante
            | ZoneName::Junkyard
            | ZoneName::Library => {
                // Only a face-down card in a pile the player is still separating takes the
                // pointer (`Turned::Down` in `game_table`).
                element.state.has(StateBits::SHOWN) && (!face_down || element.interactive)
            }
            _ => false,
        };
        if !read || element.state.has(StateBits::MOVING) || element.state.has(StateBits::HELD) {
            return None;
        }
        let name = frame.name(element.name);
        // The card's printing, when its object has one, has the art the table drew it with.
        let face = object
            .and_then(|object| {
                // A player may look at a face-down spell or permanent they control ([CR 708.5]):
                // "At any time, you may look at a face-down spell you control on the stack or a
                // face-down permanent you control". Their view names the card behind it.
                //
                // [CR 708.5]: https://yawgatog.com/resources/magic-rules/#R7085
                // In exile the face the owner sees includes the cost to cast the card.
                let own = (object.facing == Facing::Down && object.zone != ZoneName::Exile)
                    .then(|| faces.find_printed_object(object))
                    .flatten();
                own.or_else(|| faces.find_object_in_view(object, view))
            })
            .or_else(|| faces.find(name))?;
        let card_x =
            || element.corners.iter().map(|corner| corner.x).sum::<f32>() / f32::from(4_u8);
        let (x, origin, targets) = if permission_tip.is_some() {
            // Keep the side chosen when hover began. The anchor follows the card's rise
            // without laying out the tooltip again.
            let x = self
                .shown
                .as_ref()
                .filter(|shown| shown.permission_tip.is_some() && shown.slot == slot)
                .map_or_else(card_x, |shown| shown.x);
            (x, glam::Vec2::ZERO, Vec::new())
        } else {
            let bounds = kit_scene::hit::bounds(element);
            (
                card_x(),
                glam::Vec2::new(bounds.x, bounds.y),
                marked(prompt, frame),
            )
        };
        Some(Inspected {
            slot,
            face,
            x,
            origin,
            targets,
            controls: 0,
            refusal,
            permission_tip,
        })
    }
}

/// Collects the controls for the hand preview after switching inspectors can move the prompt.
pub struct PrepareBackFace<'a> {
    pub layer: &'a Layer,
    pub frame: &'a Frame,
}

impl StateUpdate<Inspector> for PrepareBackFace<'_> {
    type Output = ();

    fn apply(self, state: &mut Inspector) -> (bool, ()) {
        if state.shown_back_face().is_some() {
            gather_controls(
                (&mut state.controls, &mut state.buttons),
                self.frame,
                self.layer,
            );
        }
        (false, ())
    }
}

/// Gathers into `boxes` the boxes of the live flat-layer controls and readouts that the inspector
/// would cover or overlap, such as a pile viewer's close button, a card browser's "View Battlefield"
/// toggle, a step of the phase bar, a prompt button like Next, or the FPS monitor float, and
/// returns a hash of them that says when they change.
///
/// `buttons` gets those a press would reach: each the last frame drew as interactive, and each
/// that takes a press and was not in that frame.
///
/// Only controls still present in `layer` are included, so a panel that closed in this frame (such
/// as the game log) does not block placement with its previous frame's box. For a control the last
/// frame already drew, its visible (clipped) box is used; for one opening in this frame or waiting
/// for the table, its rest layout box is used.
fn gather_controls(
    (boxes, buttons): (&mut Vec<Rect>, &mut Vec<Rect>),
    frame: &Frame,
    layer: &Layer,
) -> u64 {
    boxes.clear();
    buttons.clear();
    layer.live_controls(floats::INSPECTOR, |id, rest, takes_press| {
        let last = (frame.resolved.iter())
            .find(|element| element.id == id && element.place == kit_frame::frame::Place::Layer);
        let pressed = last.filter(|element| element.interactive);
        let rect = pressed.map_or(rest, |element| {
            let drawn = kit_scene::hit::visible_bounds(element)
                .unwrap_or_else(|| kit_scene::hit::bounds(element));
            if (drawn.x - rest.x).abs() > 0.5 || (drawn.y - rest.y).abs() > 0.5 {
                rest
            } else {
                drawn
            }
        });
        boxes.push(rect);
        // A control that only now appears, such as a phase stop when a pile viewer closes, is
        // a button already: no later frame may come to move a panel that was put over it.
        if pressed.is_some() || (takes_press && last.is_none()) {
            buttons.push(rect);
        }
    });
    if let Some(monitor) = layer.float_rect(floats::FRAME_RATES) {
        boxes.push(monitor);
    }
    // Mana pools and player counters are readouts with no button. Use their
    // current boxes so the inspector clears badges that appeared this frame.
    for readout in floats::POOL.into_iter().chain(floats::PLAYER_COUNTERS) {
        if let Some(rect) = layer.float_rect_now(readout, |to| frame.anchor_bounds(to)) {
            boxes.push(rect);
        }
    }
    let mut hash = std::hash::DefaultHasher::new();
    for rect in boxes.iter().chain(buttons.iter()) {
        for value in [rect.x, rect.y, rect.width, rect.height] {
            std::hash::Hasher::write_u32(&mut hash, value.to_bits());
        }
    }
    std::hash::Hasher::finish(&hash)
}

/// Priority marks actions the player can take. Those marks need no space
/// around them when the inspector opens, unlike the targets of a choice.
fn keep_clear_for_prompt(prompt: Option<&PromptView>) -> bool {
    prompt.is_some_and(|prompt| !prompt.is(Purpose::Priority))
}

/// The boxes marked by a prompt that is actually asking the player to pick a card.
fn marked(prompt: Option<&PromptView>, frame: &Frame) -> Vec<Rect> {
    if !keep_clear_for_prompt(prompt) {
        return Vec::new();
    }
    let marks = StateBits::ELIGIBLE | StateBits::TARGET | StateBits::SELECTED;
    (frame.resolved.iter())
        .filter(|element| {
            element.role == Role::Card
                && element.state.0 & marks != 0
                && matches!(
                    Place::in_frame(element.place),
                    Some(Place::Card {
                        zone: ZoneName::Battlefield,
                        ..
                    })
                )
        })
        .map(|element| {
            let (mut left, mut top) = (f32::INFINITY, f32::INFINITY);
            let (mut right, mut bottom) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
            for corner in element.corners {
                left = left.min(corner.x);
                top = top.min(corner.y);
                right = right.max(corner.x);
                bottom = bottom.max(corner.y);
            }
            Rect {
                x: left,
                y: top,
                width: right - left,
                height: bottom - top,
            }
        })
        .collect()
}

/// How long the word at the permanent that forbids a click stays, in nanoseconds: the web's
/// `NOTICE_MS` of 1,800 ms.
const NOTICE: u64 = 1_800_000_000;

/// The click the open decision last refused.
#[derive(Debug)]
struct Refusal {
    /// The decision that refused it: a later decision says its own.
    decision: DecisionId,
    refused: Refused,
    /// Whether the pointer has stayed on the refused card since the click, which keeps the
    /// reason under its inspector.
    said: bool,
    /// The first frame after a click still reads the previous frame's hovered card.
    before_hover_refresh: bool,
    /// When the word at the permanent named by a timing refusal goes, once a frame has shown
    /// it: `None` until then.
    notice_until: Option<u64>,
    /// Whether the word has gone.
    notice_done: bool,
}
