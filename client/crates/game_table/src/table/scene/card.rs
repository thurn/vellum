//! Drawing for game objects that appear as cards.

use kit_base::pose::Pose;
use kit_frame::frame::{
    Band, Draw, ElementId, FrameBuilder, PaintBand, Resolved, Role, ScreenClip, StateBits,
};
use kit_fx::effects;
use kit_ui::input::FaceSize;
use vellum_protocol::prompt::ShapeBody;
use vellum_protocol::protocol::{ObjectId, ObjectView, PaidCost, PlayerView, Status, ZoneName};
use vellum_protocol::script::Subject;

use super::face::{CardLayers, card_layers, face_of, kept_face, shown_name};
use super::motion::OnStack;
use super::{SceneObject, Table};
use crate::faces::Faces;
use crate::table::labels::{
    COPY_NOTE, FACE_NOTE, LEFT_LOCKED, LOADING, OVERLAPPED, PHASED_OUT, PICKED, RIGHT_LOCKED,
    TAPPED,
};
use crate::table::look::{Dress, Look};
use crate::table::{Place, badges, doors, hands, loading, own, station, water};

/// A card to write: its object, its current record, whether it is under way with its state
/// bits and how many cards its badges stand for (0 for one whose pile's top card wears them),
/// the pose of a box that holds it with whether it rests in its slot, and the field it
/// stands in while it is stationed.
type Drawn<'a> = (
    &'a SceneObject,
    &'a ObjectView,
    (bool, u32, u64),
    (Option<Pose>, bool, (bool, Option<u64>)),
    Option<station::Field>,
);

/// The flags shared by a card in its slot and the same card held up for inspection.
fn card_flags(object: &SceneObject, shown: &ObjectView) -> u32 {
    let mut state = 0;
    if object.tapped {
        state |= TAPPED;
    }
    if object.pose.turn > 0.5 {
        state |= StateBits::FACE_DOWN;
    }
    state |= u32::from(shown.phased_out) * PHASED_OUT;
    let seen =
        shown.owner == vellum_protocol::protocol::Side::YOU || shown.zone == ZoneName::Battlefield;
    state |= u32::from(shown.hidden_pick && seen) * PICKED;
    state |= u32::from(object.overlapped) * OVERLAPPED;
    // The card itself is here only while parley holds it before the draws (`Table::reveal_pose`).
    // The Revealed Cards pile draws faces of its own.
    state |= u32::from(object.place == Place::Revealed) * StateBits::PAUSED;
    state
}

/// Dim a card the tray shows for inspection but the hand choice cannot take.
fn dim_unavailable_hand_pick(slot: ObjectId, view: &PlayerView, look: &mut Look) {
    if let Status::Deciding { decision } = &view.status
        && decision
            .prompt
            .from
            .is_some_and(|lies| lies.zone == ZoneName::Hand)
        && let ShapeBody::Pick { blocked, .. } = &decision.prompt.body
        && blocked.contains(&slot)
    {
        let dim = kit_base::tokens::ratio::WAY_DISABLED_BRIGHTNESS;
        look.tint = [(f32::from(u8::MAX) * dim).round() as u8; 3];
    }
}

impl Table {
    /// Writes the resolved element and the draw record of the card in `slot`: `object` as
    /// `view` shows it, with its motion in `state`. `under_way` controls its shadow. Its face
    /// comes from `faces`, its back from layer
    /// `back`, and how it looks is changed by `dress`. `shown_view` is the view the table shows
    /// before the script, whose face a `cover` shows until half way, and with it comes what the
    /// stack says of a spell; `waiting` is `pressable`'s.
    pub(super) fn write_card(
        &self,
        slot: usize,
        (object, shown, (under_way, mut state, worn), (held_at, landed, left_stack), field): Drawn<
            '_,
        >,
        (shown_view, faces, spell): (&PlayerView, &Faces, OnStack),
        (back, dress, waiting): (u16, &Dress<'_>, bool),
        builder: &mut FrameBuilder,
    ) {
        let resting = self.objects.cards.get(slot).copied().flatten();
        let earlier = resting.map(|r| &shown_view.objects[r.view_index as usize]);
        let face_record = kept_face(shown, earlier).unwrap_or(shown);
        let CardLayers {
            listed,
            board: face,
            full,
        } = card_layers(
            faces,
            face_record,
            spell.x,
            self.layout.style.full_card_faces,
        );
        state |= card_flags(object, shown);
        let name = shown_name(shown, listed);
        // A card the seat can see whose scan has not arrived is drawn from layer 0.
        let loading = face.is_none() && listed.is_some() && state & StateBits::FACE_DOWN == 0;
        state |= u32::from(loading) * LOADING;
        // A copy beneath the top card peeks out too little to be pressed by itself.
        // A pile is pressed through its top card. The tray makes only its own cards pressable.
        // A card the prompt's player turned face down can still be dragged back or pressed.
        let interactive = (state & StateBits::FACE_DOWN == 0 || self.turned_in_tray(slot))
            && object.copies > 0
            && !name.is_empty()
            && self.pressable(slot, (object.place, shown.zone), waiting);
        state |= u32::from(self.layout.uses_compact_land_targets(object.place))
            * StateBits::SMALL_TARGET;
        let mut look = Look::new(object.pose, face, full, state, interactive);
        let on = Subject::Object {
            slot: ObjectId(u16::try_from(slot).expect("slots are u16")),
        };
        let earlier_face = || earlier.and_then(|record| face_of(faces, record));
        // A card shown in a box (`held_at`) is drawn there, and its effects at the place
        // the table holds it.
        let effects_on_card = held_at.map_or(dress.effects, |_| &[]);
        let effects = &self.data.effects;
        let target = crate::effect::target(on);
        effects::card::look_with_face(
            builder.tier(),
            effects_on_card,
            target,
            dress.now,
            earlier_face,
            &mut look,
        );
        (dress.marks)(on, &mut look);
        if self.in_tray(slot) {
            dim_unavailable_hand_pick(shown.slot, shown_view, &mut look);
        }
        (dress.pointer)(slot, object.place, &self.camera, &mut look);
        // A released card still belongs above the tray shade while it falls
        // from the pointer and waits for the prompt's new order.
        if !under_way && look.state & StateBits::MOVING != 0 && self.in_tray(slot) {
            look.state |= StateBits::LAYOUT_MOTION;
        }
        let (jolt, at) = (
            (dress.jostle, &self.data.shown.jolt),
            (&self.layout, &self.camera),
        );
        hands::jostle(&mut look, (slot, object.place), jolt, at);
        let held = held_at.map_or(look, |pose| Look { pose, ..look });
        let at = self.write_look(
            name,
            (
                ElementId(u32::try_from(slot).expect("slots are u16")),
                Role::Card,
                object.copies,
            ),
            object.place,
            &look,
            back,
            builder,
        );
        effects::card::write(effects, dress.effects, target, dress.now, &held, builder);
        self.write_shadow((Some(slot), object.place), &look.pose, under_way, builder);
        let band = builder.node_band(at);
        // The spinner of a face that has just arrived must not finish fading on a card's back.
        if look.state & StateBits::FACE_DOWN == 0 {
            self.write_loading((slot, loading, shown), &look.pose, (dress, band), builder);
        }
        let mythic = self.mythic(name, listed, left_stack, faces);
        own::write_any(
            (slot, shown, landed, mythic),
            (&look, &self.data.own),
            (&self.fights, dress.attacks),
            (dress.now, band),
            builder,
        );
        self.write_doors((slot, at, shown), &look, dress, builder);
        let rings = (spell, field);
        self.write_rings((slot, rings), &look, (dress.now, band), builder);
        self.write_parley(object, name, faces, &look, band, builder);
        if let Some(really) = shown.really.as_deref() {
            builder.annotate(at, COPY_NOTE, really);
        }
        let on = self.badges_on(&look, band);
        let note = (dress.badges).write((shown, listed, (worn, spell.cast_for)), &on, builder);
        if let Some(note) = note {
            builder.annotate(at, FACE_NOTE, note);
        }
        if shown.revealed_top
            && !under_way
            && held_at.is_none()
            && !self.in_tray(slot)
            && object.pose.turn < 0.5
        {
            self.write_public_top(shown, object.pose, (face, back), builder);
        }
        builder.clear_owner();
    }

    /// Writes the marks of a Room's doors on the card in `slot`, whose element is at `at`, and the
    /// names of its locked halves on the element.
    fn write_doors(
        &self,
        (slot, at, shown): (usize, u32, &ObjectView),
        look: &Look,
        dress: &Dress<'_>,
        builder: &mut FrameBuilder,
    ) {
        let band = builder.node_band(at);
        doors::write(
            (&self.doors, slot, shown.doors.as_ref()),
            (look, &self.data.own),
            dress.badges.keyhole(),
            (dress.now, band),
            builder,
        );
        if let Some(doors) = &shown.doors {
            for (note, door) in [(LEFT_LOCKED, &doors.left), (RIGHT_LOCKED, &doors.right)] {
                if !door.unlocked {
                    builder.annotate(at, note, &door.name);
                }
            }
        }
    }

    fn write_parley(
        &self,
        object: &SceneObject,
        name: &str,
        faces: &Faces,
        look: &Look,
        band: PaintBand,
        builder: &mut FrameBuilder,
    ) {
        // Count the front face, even when the other side of the card is a land.
        if object.place == Place::Revealed
            && look.state & StateBits::FACE_DOWN == 0
            && faces
                .list()
                .type_line(name)
                .is_some_and(|line| !line.split_whitespace().any(|word| word == "Land"))
        {
            let own = &self.data.own;
            own::solid_outline(
                (
                    kit_base::tokens::badge::PLAQUE_GOLD,
                    look.pose.opacity,
                    own.mythic_stack.rim.outer,
                ),
                (look, own),
                band,
                builder,
            );
        }
    }

    /// Writes what stands round the card in `slot` while the stack waits: the light of a `spell`
    /// whose gift was promised, the water of one that waterbends, or the `field` of a permanent
    /// whose station ability is there.
    fn write_rings(
        &self,
        (slot, (spell, field)): (usize, (OnStack, Option<station::Field>)),
        look: &Look,
        (now, band): (u64, PaintBand),
        builder: &mut FrameBuilder,
    ) {
        if spell.cast_for == Some(&PaidCost::Gift) {
            own::promised_gift((look, &self.data.own), band, builder);
        }
        if spell.waterbends {
            water::ring(slot, (look, &self.data.own), (now, band), builder);
        }
        if let Some(field) = field {
            station::write(field, (look, &self.data.own), band, builder);
        }
    }

    /// Writes the shimmer and spinner of the card in `slot`, posed at `pose`, while its scan is
    /// `loading` or has just arrived (`table::loading`), at the time `dress` gives and with the
    /// spinner's layers its badges hold. Marks on a card in a hand, on the stack or in flight
    /// lie in the band of raised marks, as `write_look` places the card itself.
    fn write_loading(
        &self,
        (slot, loading, shown): (usize, bool, &ObjectView),
        pose: &Pose,
        (dress, band): (&Dress<'_>, PaintBand),
        builder: &mut FrameBuilder,
    ) {
        let marks = if pose.position.z < self.data.light.on_table_below {
            Band::TableMarks
        } else {
            Band::RaisedMarks
        };
        loading::write(
            (&self.loads, slot, loading),
            (pose, &self.data.own),
            (dress.now, band.records(marks)),
            (dress.badges, shown, self.data.hud.thinking.turn_ns()),
            builder,
        );
    }

    /// The badges share the card's paint band, matching `own::write`.
    pub(super) fn badges_on(&self, look: &Look, band: PaintBand) -> badges::On {
        badges::On {
            pose: look.pose,
            band: band.records(Band::TableMarks),
            opacity: look.pose.opacity,
            show_copy_label: self.layout.style.show_copy_labels,
        }
    }

    /// Writes the resolved element and the draw record of a card named `name` with this `id`
    /// and `role`, resting at `place` and drawn as `look` says, with its back from layer `back`.
    /// Returns the element's index in `Frame::resolved`.
    pub(in crate::table) fn write_look(
        &self,
        name: &str,
        (id, role, copies): (ElementId, Role, u64),
        place: Place,
        look: &Look,
        back: u16,
        builder: &mut FrameBuilder,
    ) -> u32 {
        let transform = look.pose.transform();
        let slot = id.0 as usize;
        let boxed = role == Role::Card && self.in_box(slot);
        let shown = role == Role::Card && (boxed || self.in_tray(slot));
        let clip = if look.state & StateBits::HELD != 0 {
            None
        } else if boxed {
            self.shown_clip(slot, look.state & StateBits::RAISED != 0)
        } else if shown {
            self.tray_clip(slot).map(|rect| ScreenClip::cut(rect, None))
        } else {
            None
        };
        let at = builder.resolved(
            name,
            Resolved {
                id,
                parent: u32::MAX,
                role,
                name: kit_frame::frame::NameRef::default(),
                place: place.into(),
                pose: Some(look.pose),
                corners: self.camera.card_corners(transform),
                depth: self.camera.depth(look.pose.position),
                opacity: look.pose.opacity,
                clip: clip.map(|clip| clip.bounds),
                interactive: look.interactive,
                state: StateBits(look.state | if shown { StateBits::SHOWN } else { 0 }),
                face: look.face,
                count: copies,
                annotations: Default::default(),
            },
        );
        let opacity = (look.pose.opacity.clamp(0.0, 1.0) * f32::from(u8::MAX)).round() as u8;
        let [red, green, blue] = look.tint;
        // The full-size face, once it has landed, or the board-size one enlarged.
        let (size, layer, back) = match (look.face, look.full) {
            (Some(_), Some([full, full_back])) => (FaceSize::Full, full, full_back),
            (face, _) => (FaceSize::Board, face.unwrap_or(0), back),
        };
        // A fading, dissolving or whitening card blends among its own marks so they stay
        // visible and the records beneath it show through.
        // Cards held in a box (`table::shown`) or tray (`prompts::screen`) draw over the
        // flat layer.
        let resting = if opacity == 255 && look.dissolve <= 0.0 && look.whiten <= 0.0 {
            Band::Opaque
        } else if look.pose.position.z < self.data.light.on_table_below {
            Band::TableMarks
        } else {
            Band::RaisedMarks
        };
        let scissor = clip
            .and_then(|clip| builder.screen_clip(clip, self.camera.window.scale))
            .unwrap_or(0);
        builder.draw_card(
            at,
            resting,
            Draw::card(
                transform,
                [red, green, blue, opacity],
                size,
                layer,
                back,
                look.dissolve,
                look.whiten,
            )
            .with_clip(scissor),
        );
        at
    }
}
