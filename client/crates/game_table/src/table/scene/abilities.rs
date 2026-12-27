//! The abilities on the stack, which the table draws as cards: each wears its source's picture
//! with a plate that says the ability.

use crate::table::labels::ABILITY_ROLE;
use vellum_protocol::card_records::PrintingIx;
use vellum_protocol::prompt::Purpose;
use vellum_protocol::protocol::{ObjectView, PlayerView, StackItem, Status, ZoneName};
use vellum_protocol::script::{Act, Subject};

use super::{Motion, Place, SceneObject, Table, ability_track};
use crate::faces::Faces;
use crate::table::look::{Dress, Look};
use crate::table::scroll::Saga;
use crate::table::{station, water};
use kit_frame::frame::{FrameBuilder, StateBits, ability_element};
use kit_fx::effects;
use kit_space::motion::Track;

impl Table {
    /// Writes each ability on the stack as a card: those of the view the table shows, and
    /// while a script plays, those it leads to and those it moves on their way.
    pub(super) fn write_abilities(
        &self,
        view: &PlayerView,
        motion: Option<Motion<'_>>,
        faces: &Faces,
        (back, dress): (u16, &Dress<'_>),
        builder: &mut FrameBuilder,
    ) {
        for id in self.shown_abilities(motion) {
            builder.visit();
            let Some((object, (held, item), under_way)) =
                self.ability_at(id, view, motion, builder)
            else {
                continue;
            };
            if object.visible {
                let dimmed = motion.is_none() && dim_ability(held, item, object.view_index);
                self.write_ability(
                    id,
                    (&object, held.ability_printing(item), item, under_way),
                    dimmed,
                    faces,
                    (back, dress),
                    builder,
                );
            }
        }
    }

    /// The field round the card in `slot`, whose record is `drawn`: it stands while the stack
    /// shows a station ability of it, and fades once the last has left.
    pub(super) fn field(
        &self,
        slot: usize,
        (view, drawn): (&PlayerView, &ObjectView),
        motion: Option<Motion<'_>>,
        now: u64,
        builder: &mut FrameBuilder,
    ) -> Option<station::Field> {
        if drawn.zone != ZoneName::Battlefield {
            self.fields.forget(slot);
            return None;
        }
        let lit = drawn.station.is_some()
            && self.shown_abilities(motion).any(|id| {
                let ours = matches!(
                    self.ability_item(id, view, motion),
                    Some((_, StackItem::Ability { station: true, source: Some(source), .. }))
                        if *source == drawn.slot
                );
                ours && (self.ability_at(id, view, motion, builder))
                    .is_some_and(|(object, _, _)| object.visible)
            });
        self.fields.at(slot, lit, now)
    }

    /// The Saga whose chapter ability is topmost of those the stack shows, with every chapter of
    /// it that waits there. Another spell or ability may lie above it.
    pub(super) fn chapter_on_stack(
        &self,
        view: &PlayerView,
        motion: Option<Motion<'_>>,
        faces: &Faces,
        builder: &mut FrameBuilder,
    ) -> Option<Saga> {
        let mut found: Option<(u32, Saga)> = None;
        // Abilities are numbered as they go on the stack, so the highest number is on top. The
        // second pass adds that Saga's other chapters.
        for _ in 0..2 {
            for id in self.shown_abilities(motion) {
                // Only a chapter ability's pose matters here, so read its item first.
                let Some((
                    held,
                    item @ StackItem::Ability {
                        source,
                        name,
                        chapter: Some(chapter),
                        chapters: Some(chapters),
                        ..
                    },
                )) = self.ability_item(id, view, motion)
                else {
                    continue;
                };
                let Some((object, _, _)) = self.ability_at(id, view, motion, builder) else {
                    continue;
                };
                if !object.visible {
                    continue;
                }
                let bit = 1_u32.checked_shl(u32::from(*chapter)).unwrap_or(0);
                match &mut found {
                    Some((_, saga)) if saga.source == *source => saga.waiting |= bit,
                    Some((top, _)) if *top >= id => {}
                    _ => {
                        let printing = held.ability_printing(item);
                        let list = faces.list();
                        let (Some(face), Some(scroll)) = (
                            list.ability_source(name, printing),
                            list.scroll(name, printing),
                        ) else {
                            continue;
                        };
                        let saga = Saga {
                            source: *source,
                            face,
                            scroll,
                            chapters: *chapters,
                            waiting: bit,
                        };
                        found = Some((id, saga));
                    }
                }
            }
            found?;
        }
        found.map(|(_, saga)| saga)
    }

    /// The numbers of the abilities this frame may draw, each once: those shown, then those
    /// only the script's view holds, then those only a track holds.
    fn shown_abilities<'a>(&'a self, motion: Option<Motion<'a>>) -> impl Iterator<Item = u32> + 'a {
        let shown = self.objects.abilities.iter().map(|(id, _)| *id);
        let finals = motion.map_or(&[][..], |motion| &motion.finals.abilities[..]);
        let moved = motion.map_or(&[][..], |motion| motion.ability_tracks);
        let finals = finals
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| self.objects.ability(*id).is_none());
        let moved = moved.iter().map(|(id, _)| *id).filter(move |id| {
            self.objects.ability(*id).is_none()
                && motion.is_none_or(|motion| motion.finals.ability(*id).is_none())
        });
        shown.chain(finals).chain(moved)
    }

    /// The ability numbered `id` as this frame draws it, as `object_at` gives a card, with its
    /// item on the stack and the view that holds the item, whose objects say which printing
    /// the ability's source shows.
    ///
    /// A triggered ability that goes on the stack and resolves within one script, such as an
    /// enters trigger that resolves at once, is on neither the stack of the view before the
    /// script nor that of the view it leads to. Its track still moves it, so it takes its item
    /// from the script's own `emerge` step and its place on its controller's side of the stack.
    fn ability_at<'v>(
        &self,
        id: u32,
        view: &'v PlayerView,
        motion: Option<Motion<'v>>,
        builder: &mut FrameBuilder,
    ) -> Option<(SceneObject, (&'v PlayerView, &'v StackItem), bool)> {
        let resting = self.objects.ability(id);
        let Some((motion, track)) = ability_moving(id, motion) else {
            return resting
                .and_then(|object| Some((object, (view, item_of(view, &object)?), false)));
        };
        builder.segment();
        let pose = track.pose_at(motion.t);
        let item = self.ability_item(id, view, Some(motion))?;
        let object = if let Some(object) = motion.finals.ability(id).or(resting) {
            object
        } else {
            let StackItem::Ability { controller, .. } = item.1 else {
                return None;
            };
            SceneObject {
                pose,
                place: Place::Card {
                    zone: ZoneName::Stack,
                    side: *controller,
                    row: None,
                },
                visible: true,
                tapped: false,
                copies: item.1.count(),
                overlapped: false,
                view_index: 0,
                partner: None,
            }
        };
        let object = SceneObject {
            pose,
            visible: pose.opacity > 0.0,
            ..object
        };
        Some((
            object,
            item,
            track.moving(motion.t) || track.paused(motion.t),
        ))
    }

    /// The stack item of the ability numbered `id` and the view that holds it, as `ability_at`
    /// gives them, found without evaluating the ability's pose.
    fn ability_item<'v>(
        &self,
        id: u32,
        view: &'v PlayerView,
        motion: Option<Motion<'v>>,
    ) -> Option<(&'v PlayerView, &'v StackItem)> {
        let resting = self.objects.ability(id);
        let Some((motion, _)) = ability_moving(id, motion) else {
            return Some((view, item_of(view, &resting?)?));
        };
        match (motion.finals.ability(id), resting) {
            (Some(object), _) => Some((motion.view, item_of(motion.view, &object)?)),
            (None, Some(object)) => Some((view, item_of(view, &object)?)),
            (None, None) => Some((motion.view, emerging_item(motion.view, id)?)),
        }
    }

    /// Writes the resolved element and the draw record of the ability numbered `id`: `object`,
    /// the stack's `item`, moving if `under_way`, drawn as a card with the board-size
    /// plate face of the ability (its source's picture wearing a plate that says it), or its
    /// source's face while it has none, or the blank layer 0 when no face has its name. The
    /// picture is that of `printing`, the printing the source object shows, when it has one.
    fn write_ability(
        &self,
        id: u32,
        (object, printing, item, under_way): (&SceneObject, Option<PrintingIx>, &StackItem, bool),
        dimmed: bool,
        faces: &Faces,
        (back, dress): (u16, &Dress<'_>),
        builder: &mut FrameBuilder,
    ) {
        let StackItem::Ability {
            name,
            triggered,
            chapter,
            nth,
            text,
            taps_to_pay,
            title,
            speed,
            ..
        } = item
        else {
            return;
        };
        // The plate face says the ability over its source's picture (`FaceList::ability_face`).
        // An ability with no source object, such as the monarch's (CR 726.2), is drawn with the
        // card its name names, "The Monarch", as Arena draws it (`gIhJjyoJ0_M` 38:23). One whose
        // name names no face shows the blank layer 0.
        let shown =
            faces
                .list()
                .ability_face(name, printing, *triggered, *nth, (text.as_deref(), *speed));
        // Until the plate face's board-size layer lands, the source's face stands in.
        let face = shown
            .and_then(|face| faces.board_layer_of(face))
            .or_else(|| faces.board_layer_of(faces.list().ability_source(name, printing)?));
        // The phone layout draws the battlefield frame here too, as the web interface's does.
        let full = shown
            .filter(|_| self.layout.style.full_card_faces)
            .and_then(|face| faces.full_layers(Some(face)));
        let state = if under_way { StateBits::MOVING } else { 0 };
        let mut look = Look::new(object.pose, face, full, state, false);
        let on = Subject::Ability { id };
        let effects = &self.data.effects;
        let target = crate::effect::target(on);
        effects::card::look(
            builder.tier(),
            dress.effects,
            target,
            dress.now,
            face,
            &mut look,
        );
        if dimmed {
            let dim = kit_base::tokens::ratio::WAY_DISABLED_BRIGHTNESS;
            look.tint = [(f32::from(u8::MAX) * dim).round() as u8; 3];
        }
        (dress.marks)(on, &mut look);
        // An ability does nothing when pressed unless the open prompt may choose it.
        look.interactive =
            look.state & StateBits::ELIGIBLE != 0 && !under_way && self.takes_presses(object.place);
        let at = self.write_look(
            title.as_deref().unwrap_or(name),
            (ability_element(id), ABILITY_ROLE, object.copies),
            object.place,
            &look,
            back,
            builder,
        );
        effects::card::write(effects, dress.effects, target, dress.now, &look, builder);
        self.write_shadow((None, object.place), &look.pose, under_way, builder);
        if *taps_to_pay == Some(true) {
            water::ring(
                usize::try_from(id).unwrap_or(usize::MAX),
                (&look, &self.data.own),
                (dress.now, builder.node_band(at)),
                builder,
            );
        }
        if let Some(number) = chapter {
            let on = self.badges_on(&look, builder.node_band(at));
            dress.badges.write_chapter_trigger(*number, &on, builder);
        }
        if object.copies > 1 {
            let on = self.badges_on(&look, builder.node_band(at));
            dress.badges.write_copies(object.copies, &on, builder);
        }
        builder.clear_owner();
    }
}

/// Arena dims a station ability while picking its payment (`lD1ugQMKlDo` 1:04:15.0)
/// and the resolving ability while picking a discard (`K4pLirrqGmg` 28:10 and 52:22).
fn dim_ability(view: &PlayerView, item: &StackItem, index: u32) -> bool {
    let Status::Deciding { decision } = &view.status else {
        return false;
    };
    // `stack_with_resolving` puts the ability asking the question after the regular stack.
    (decision.prompt.is(Purpose::Discard) && index as usize == view.stack.len())
        || (decision.prompt.is(Purpose::Station)
            && matches!(item, StackItem::Ability { station: true, .. }))
}

/// The item of `view`'s stack that `object`, one of its abilities, stands for.
fn item_of<'v>(view: &'v PlayerView, object: &SceneObject) -> Option<&'v StackItem> {
    view.stack_with_resolving().nth(object.view_index as usize)
}

/// The script's motion and the track that moves the ability numbered `id`, if one does.
fn ability_moving(id: u32, motion: Option<Motion<'_>>) -> Option<(Motion<'_>, &Track)> {
    let motion = motion?;
    let track = ability_track(motion.ability_tracks, id)?;
    (!track.segments().is_empty()).then_some((motion, track))
}

/// The item that the `emerge` step of `view`'s script puts on the stack as the ability numbered
/// `id`.
fn emerging_item(view: &PlayerView, id: u32) -> Option<&StackItem> {
    view.script
        .as_ref()?
        .beats
        .iter()
        .flatten()
        .find_map(|step| match &step.act {
            Act::Emerge {
                id: emerged, item, ..
            } if *emerged == id => Some(item),
            _ => None,
        })
}
