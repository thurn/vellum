//! The library, graveyard, exile, ante and Attraction piles (docs/vellum-3d.md, "Cards have real heights"): each
//! card one card `layer` (`card.json`) above the last, so that a 60-card library is 18 millimetres tall.
//!
//! - A pile draws few records however tall it is. Only its top card and the card under it are
//!   drawn as cards, the second so that it shows while the top one leaves. The cards beneath
//!   them keep their scene objects and resting poses but are not drawn (`Rest::visible` is
//!   false), so that a card taken from the middle of a pile starts where it lay. In their
//!   place at most fifteen flat records draw their edges as the web interface does: dark rims
//!   with light lines, spread to the right of the viewer's piles and below the opponent's
//!   (`write_side`).
//! - Each pile that holds a card has one resolved element, `Role::Pile`, named as the web
//!   interface's `pileName` names it ("Your library", "Opponent's exile"), whose corners are
//!   its top card's. The client shows its count as a float beside it (`hud::piles`).
//! - Where a pile lies is a point of the screen, copied from the web interface's `PILES`
//!   (`ui/src/game/pileLook.ts`), which keeps each side's piles in their corner of the window
//!   at any window shape. When a region fit supplies a projected anchor, that point is
//!   where the web draws the middle of the pile's top card, which stays there however many
//!   cards the pile holds: the pile stands wherever puts its top card under it, and its cards
//!   are as wide as the web's and lean back toward the camera until they are as tall. Otherwise
//!   (the phone layout) the pile's bottom card stands on the point of the table under it.

mod anchor;
mod attractions;
pub(in crate::table) use attractions::lay_deck;
mod clearance;
mod edges;
mod rims;
use rims::{facing, layer_centre, rim_offset, write_side};
mod slots;
pub use slots::{COUNTED_PILES, PILE_IDS, PILE_SLOTS, PileSlots, is_card_pile, is_own_pile};
use slots::{OWN_ZONES, ZONES};

use glam::{Vec2, Vec3};
use vellum_protocol::protocol::{ObjectId, ObjectView, Side, ZoneName};

use super::clearance::dock_column;
use super::look::Dress;
use super::place::{Placement, Rest, turn};
use super::scene::{Motion, Objects, SceneObject, Table};
use super::tray_layout::TrayKind;
use super::{Camera, Layout, Place};
use kit_base::data::Card;
use kit_base::pose::Pose;
use kit_base::tokens::size;
use kit_frame::frame::{ElementId, ElementLook, FrameBuilder, NameRef, Resolved, Role, StateBits};
use kit_space::arrange::Pile;

/// One pile as the table shows it at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PileShown {
    /// How many cards it holds.
    pub count: usize,
    /// The point of the table its bottom card's centre lies on.
    pub base: Vec2,
    /// The slot of its top card; none for an empty pile.
    pub top: Option<ObjectId>,
    /// How large its cards are against a card's printed size.
    pub scale: f32,
    /// How far its cards lean back from lying flat toward the camera, in radians.
    pub tilt: f32,
    /// How far its cards are sheared, as the web leans a pile's cards toward its vanishing
    /// point (`Pose::skew`).
    pub skew: f32,
}

impl PileShown {
    /// Where the pile's element and count stand, given `top`, where its top card rests: over
    /// that card while it lies on the pile, and over the place it would lie in while it lies
    /// beside the pile, as the cards the opponent looks at from the top of a library do
    /// (`table::lifted`), so that the library's element and count stay over the pile.
    fn shown_top(&self, top: Pose, card: Card, tolerance: f32) -> Pose {
        let layer = self.count.max(1) - 1;
        let base = bottom_pose(card, self.base, self.scale, self.tilt, self.skew);
        let on_pile = Pile::vertical(card).pose(base, layer);
        if top.position.truncate().distance(self.base) <= tolerance {
            top
        } else {
            Pose {
                turn: top.turn,
                ..on_pile
            }
        }
    }
}

fn pile_place(side: Option<Side>, zone: ZoneName) -> Place {
    match side {
        Some(side) => Place::Card {
            zone,
            side,
            row: None,
        },
        None => Place::SharedPile(zone),
    }
}

/// Fits the pile's anchor and facing. A fitted pile keeps its top card at the web's
/// screen position and size. Its bottom moves, and its cards shrink slightly as the
/// top rises toward the eye. Otherwise the pile starts at the table point under its slot.
pub(super) fn fit(
    layout: &Layout,
    camera: &Camera,
    (side, zone): (Option<Side>, ZoneName),
    (count, top): (usize, Option<ObjectId>),
) -> PileShown {
    // Desktop extends the strip past exile. Phone keeps exile beneath the graveyard,
    // leaving the third position free. Both use the exile pile's tilt and skew.
    let zone_index = ZONES.iter().position(|z| *z == zone).unwrap_or(2);
    let anchor =
        |points: [Vec2; 3]| points[zone_index] + (points[2] - points[1]) * past_exile(layout, zone);
    let mut nominal = nominal_scale(layout, side);
    if zone == ZoneName::AttractionDeck {
        nominal *= layout.pile.attractions.deck_scale;
    }
    let mut pile = PileShown {
        count,
        top,
        scale: nominal,
        ..PileShown::default()
    };
    let Some(fitted) = layout.fitted_piles else {
        let anchor = match side {
            Some(side) => anchor(layout.region(side).piles),
            None => anchor(layout.shared_piles),
        };
        pile.base = camera.on_table(anchor);
        if let Some(side) = side.filter(|_| zone == ZoneName::Ante)
            && crowded(layout, camera, side, (anchor, nominal))
        {
            // Behind the library, toward the middle of the table.
            let library = layout.region(side).piles[0];
            let behind = -library.y.signum() * camera.data.card.height * nominal;
            pile.base = camera.on_table(library) + Vec2::Y * behind;
        }
        // On a desktop grid of three or more players, the leftmost top opponent's Attraction
        // deck or junkyard can stand under the top-left log toggle. Move it toward their library
        // into the third pile's column so it clears the button and the step stops beneath it.
        if let Some(side) = side
            && matches!(zone, ZoneName::AttractionDeck | ZoneName::Junkyard)
            && layout.bands.is_none()
            && layout.regions.len() > 2
        {
            let at = camera.to_screen(pile.base.extend(0.0));
            let card_w = camera.data.card.width
                * nominal
                * camera.points_per_millimetre(pile.base.extend(0.0));
            let card_h = camera.data.card.height
                * nominal
                * camera.points_per_millimetre(pile.base.extend(0.0));
            let log_edge = kit_base::tokens::size::ICON_BUTTON
                + kit_base::tokens::space::L
                + kit_base::tokens::space::S;
            if at.x - card_w / 2.0 < log_edge && at.y - card_h / 2.0 < log_edge {
                pile.base.x = camera.on_table(layout.region(side).piles[2]).x;
            }
        }
        return pile;
    };

    let own = side.and_then(|side| layout.region(side).fitted);
    let at = if let Some(own) = own {
        pile.tilt = own.piles.tilt;
        pile.skew = own.piles.skew[zone_index];
        anchor(own.piles.tops)
    } else {
        pile.tilt = fitted.shared_tilt;
        pile.skew = fitted.shared_skew[zone_index];
        anchor(fitted.shared_tops)
    };
    let bottom = Pile::vertical(camera.data.card).fit_top(camera, at, count, nominal, pile.tilt);
    pile.scale = bottom.scale;
    pile.base = bottom.position.truncate();
    pile
}

/// Whether an ante pile at `anchor`, its place in line with `side`'s other piles, would pass
/// the edge of their region or lie under the prompt dock. A region of a six-player table is
/// too narrow for four piles.
fn crowded(layout: &Layout, camera: &Camera, side: Side, (anchor, scale): (Vec2, f32)) -> bool {
    let region = layout.region(side);
    let at = camera.on_table(anchor);
    let screen = |across: f32| camera.to_screen((at + Vec2::X * across).extend(0.0));
    let half = camera.data.card.width * scale / 2.0;
    let (from, to) = (screen(-half), screen(half));
    let (left, right) = region.screen_edges(camera);
    let docked = dock_column(layout, camera).is_some_and(|(min, _)| to.x > min.x && to.y > min.y);
    from.x < left || to.x > right || docked
}

/// How far past the exile pile's place `zone`'s pile stands, in steps from pile to pile.
fn past_exile(layout: &Layout, zone: ZoneName) -> f32 {
    let ante = f32::from(u8::from(layout.pile_visible(ZoneName::Exile)));
    let attractions = &layout.pile.attractions;
    let beside_ante = layout.attraction_piles.unwrap_or(0.0);
    match zone {
        ZoneName::Ante => ante,
        ZoneName::AttractionDeck => attractions.deck + beside_ante,
        ZoneName::Junkyard => layout.junkyard_place() + beside_ante,
        _ => 0.0,
    }
}

/// The bottom card's pose, with the pile's painted shear.
fn bottom_pose(card: Card, base: Vec2, scale: f32, tilt: f32, skew: f32) -> Pose {
    Pose {
        skew,
        ..Pile::bottom(card, base, scale, tilt)
    }
}

/// How large `side`'s pile cards are against a card's printed size.
pub(super) fn nominal_scale(layout: &Layout, side: Option<Side>) -> f32 {
    side.map_or(layout.shared_pile_scale, |side| {
        layout.region(side).pile_scale
    })
}

/// Places a library, graveyard, exile, ante or junkyard pile, `objects` bottom first. Each card rests
/// one card `layer` above the last, and only the top two are drawn. A card lies
/// face up where its face is known to the viewer, as a known top card shows face up on its
/// library (UI Conventions, "Known cards in a library").
///
/// When the layout is fitted to the web, the card just below the top follows the same
/// screen offset as the painted rim, so the two line up while the top card leaves.
pub(super) fn lay_pile(
    placement: &mut Placement,
    objects: &[&ObjectView],
    (side, zone): (Option<Side>, ZoneName),
    (layout, camera): (&Layout, &Camera),
) {
    let count = objects.len();
    let pile = fit(
        layout,
        camera,
        (side, zone),
        (count, objects.last().map(|object| object.slot)),
    );
    let card = camera.data.card;
    let layers = Pile::vertical(card);
    let bottom = bottom_pose(card, pile.base, pile.scale, pile.tilt, pile.skew);
    let rim_scale = layout.fitted_piles.map(|fit| fit.rim_scale);
    let rim_side = facing(layout, side);
    let place = pile_place(side, zone);
    for (height, object) in objects.iter().enumerate() {
        let mut pose = Pose {
            turn: turn(object),
            ..layers.pose(bottom, height)
        };
        if let Some(rim_scale) = rim_scale
            && height + 2 == count
        {
            let top = layers.pose(bottom, count - 1);
            let offset = rim_offset(&layout.pile, rim_side, 1.0) * rim_scale;
            let point = camera.to_screen(top.position) + offset;
            pose.position = layer_centre(camera, top, point, card.layer);
        }
        placement.set(
            object.slot,
            Rest {
                pose,
                place,
                visible: height + 2 >= count,
                copies: 1,
                overlapped: false,
            },
        );
    }
    placement.piles[PileShown::index(side, zone)] = pile;
}

/// The cards each pile shows at one moment of a script (`Table::piles_now`).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct PilesNow {
    /// How many of each pile's cards at rest, in `PileShown::index` order, are off it.
    left: PileSlots<usize>,
    /// The slots of the top two cards still on each pile, top first, with their heights.
    top: PileSlots<[Option<(usize, f32)>; 2]>,
    /// Whether `top` was worked out: at rest it is not, and every card is drawn as it rests.
    worked_out: bool,
    /// One past the last pile `top` holds a card of, so that `shows` reads only the piles of
    /// the sides a game seats: a two-player game's are the first nine.
    end: usize,
}

impl PilesNow {
    /// Whether the card in `slot` is one of the top two cards still on its pile. A card that
    /// rests undrawn beneath a pile's top two is drawn once the cards above it leave, as one
    /// after another leaves when a spell draws or mills several: otherwise the pile shows only
    /// the dark rims `write_side` draws for the cards beneath, a black card where its top card
    /// should be.
    pub(super) fn shows(&self, slot: usize) -> bool {
        self.worked_out
            && self.top[..self.end]
                .iter()
                .flatten()
                .flatten()
                .any(|&(shown, _)| shown == slot)
    }
}

/// Whether a card that rests undrawn in a pile, `resting`, is drawn where the script leaves it,
/// `last`, in the same pile, as the cards a look lifts beside a library uncover the cards
/// beneath them. Such a card is drawn from the script's start, beneath the cards that still
/// cover it.
pub(super) fn uncovered(resting: SceneObject, last: Option<SceneObject>) -> bool {
    let in_pile = match resting.place {
        Place::SharedPile(_) => true,
        Place::Card {
            zone, row: None, ..
        } => is_card_pile(zone),
        _ => false,
    };
    in_pile
        && !resting.visible
        && last.is_some_and(|last| last.visible && last.place == resting.place)
}

/// Places `side`'s exile, `objects` bottom first, on the phone layout: under that side's
/// graveyard, whose base is `at`, and never drawn, as the web's `ui/src/stage/phone.ts` places it
/// (docs/ui-conventions.md, "The phone"). The phone keeps the third pile's place in the
/// opponent's strip for the Revealed Cards pile, and lists exile in the graveyard's sheet. Each
/// card lies flat beneath the graveyard's bottom card, so a card flown into exile lands under
/// the graveyard rather than on it. The pile has no top card, so it writes no element and no
/// side record, though `PileShown::count` still counts its cards.
pub(super) fn lay_unseen_exile(
    placement: &mut Placement,
    objects: &[&ObjectView],
    side: Option<Side>,
    (layout, camera): (&Layout, &Camera),
) {
    let scale = nominal_scale(layout, side);
    let anchor = match side {
        Some(side) => layout.region(side).piles[1],
        None => layout.shared_piles[1],
    };
    let at = camera.on_table(anchor);
    let pile = Pile { step: Vec3::ZERO };
    let card = camera.data.card;
    let bottom = Pose {
        position: at.extend(card.layer * layout.pile.hidden_pile_layer),
        scale,
        ..Pose::default()
    };
    let place = pile_place(side, ZoneName::Exile);
    for (layer, object) in objects.iter().enumerate() {
        let pose = Pose {
            turn: turn(object),
            ..pile.pose(bottom, layer)
        };
        placement.set(
            object.slot,
            Rest {
                pose,
                place,
                visible: false,
                copies: 1,
                overlapped: false,
            },
        );
    }
    placement.piles[PileShown::index(side, ZoneName::Exile)] = PileShown {
        count: objects.len(),
        base: at,
        top: None,
        scale,
        tilt: 0.0,
        skew: 0.0,
    };
}

impl Table {
    /// Where a card leaving `side`'s pile of `zone` starts: on top of the pile (or at its base
    /// when `count == 0`). When the layout hides exile beneath the graveyard (the phone layout),
    /// returns that hidden exile pose.
    #[must_use]
    pub fn pile_top_pose(&self, side: Option<Side>, zone: ZoneName, count: usize) -> Pose {
        let (layout, camera) = (self.layout(), self.camera());
        let card = camera.data.card;
        if layout.pile_visible(zone) {
            let pile = fit(layout, camera, (side, zone), (count, None));
            let bottom = bottom_pose(card, pile.base, pile.scale, pile.tilt, pile.skew);
            Pile::vertical(card).pose(bottom, count.saturating_sub(1))
        } else {
            let scale = nominal_scale(layout, side);
            let anchor = match side {
                Some(side) => layout.region(side).piles[1],
                None => layout.shared_piles[1],
            };
            let at = camera.on_table(anchor);
            Pose {
                position: at.extend(card.layer * layout.pile.hidden_pile_layer),
                scale,
                ..Pose::default()
            }
        }
    }

    /// How many cards the pile numbered `index` (`PileShown::index`) holds as the table stands
    /// now, whether or not a box of the flat layer shows its top card.
    #[must_use]
    pub fn pile_count(&self, index: usize) -> usize {
        self.objects.piles[index].count
    }

    /// `side`'s pile of `zone` as the table shows it at rest: how many cards it holds and its
    /// top card's corners on screen, in logical points. None for an empty pile.
    #[must_use]
    pub fn pile(&self, side: Option<Side>, zone: ZoneName) -> Option<(usize, [Vec2; 4])> {
        self.pile_in(self.objects(), side, zone)
    }

    /// Projects a pile from a prepared view, which may still be waiting for playback.
    #[must_use]
    pub fn pile_in(
        &self,
        objects: &Objects,
        side: Option<Side>,
        zone: ZoneName,
    ) -> Option<(usize, [Vec2; 4])> {
        let pile = objects.piles[PileShown::index(side, zone)];
        let top = usize::from(pile.top?.0);
        // Match the pile element's visibility when a tray, box or script step has moved
        // its top card while the pile still holds its previous count.
        let object = objects.cards.get(top)?.as_ref()?;
        if self.in_box(top) || self.in_tray(top) || object.place != pile_place(side, zone) {
            return None;
        }
        let top = pile.shown_top(
            object.pose,
            self.camera().data.card,
            self.layout().pile.top_tolerance,
        );
        Some((pile.count, self.camera().card_corners(top.transform())))
    }

    /// Which cards each pile shows at this moment of `motion`, or at rest without one. A card is
    /// off its pile while a prompt's tray or a box holds it, or the tray or a box moves it at `now`,
    /// while it rests beside the pile, as the cards a look lifts do, while its track carries it,
    /// once its track has begun when the script leaves it in another zone or beside the pile,
    /// and while that track holds it at the tray it came from.
    /// Allocates nothing: the table works this out on every frame.
    pub(super) fn piles_now(&self, motion: Option<Motion<'_>>, now: u64) -> PilesNow {
        let mut piles_now = PilesNow::default();
        if let Some(motion) = motion {
            piles_now.open_decks(motion);
        }
        let tolerance = self.layout().pile.top_tolerance;
        let piles = &self.objects.piles;
        let lies_on = |pose: &Pose, index: usize| {
            pose.position.truncate().distance(piles[index].base) <= tolerance
        };
        // At rest, with no tray up, no box and every pile's top card on its pile rather than
        // lifted beside it by a look, every card lies where `lay_pile` put it.
        let (tray, shown) = (
            self.held.is_some() || self.tray_moving(now),
            self.any_shown(),
        );
        let lifted = piles.iter().enumerate().any(|(index, pile)| {
            pile.top
                .and_then(|top| {
                    self.objects
                        .cards
                        .get(usize::from(top.0))
                        .copied()
                        .flatten()
                })
                .is_some_and(|top| !lies_on(&top.pose, index))
        });
        if motion.is_none() && !tray && !shown && !lifted {
            return piles_now;
        }
        piles_now.worked_out = true;
        for (slot, resting) in self.objects.cards.iter().enumerate() {
            let Some(resting) = resting else {
                continue;
            };
            let (side, zone) = match resting.place {
                Place::Card {
                    zone,
                    side,
                    row: None,
                } if is_card_pile(zone) => (Some(side), zone),
                Place::SharedPile(zone) => (None, zone),
                _ => continue,
            };
            // The phone keeps exile under the graveyard, never drawn (`lay_unseen_exile`).
            if !self.layout().pile_visible(zone) {
                continue;
            }
            let index = PileShown::index(side, zone);
            let off = !lies_on(&resting.pose, index);
            let leaves = off
                || motion.is_some_and(|motion| {
                    let last = motion.finals.cards.get(slot).copied().flatten();
                    let elsewhere = last.is_none_or(|last| {
                        last.place != resting.place || !lies_on(&last.pose, index)
                    });
                    motion.tracks.get(slot).is_some_and(|track| {
                        let left_for_tray = || {
                            self.handed_from_tray(slot)
                                && track
                                    .segments()
                                    .first()
                                    .is_some_and(|step| !lies_on(&step.from, index))
                        };
                        (track.begun(motion.t)
                            || (elsewhere && (track.acted(motion.t) || left_for_tray())))
                            && (elsewhere || !track.settled(motion.t))
                    })
                });
            if leaves
                || (tray && (self.in_tray(slot) || self.tray_carries(slot, now)))
                || (shown && (self.in_box(slot) || self.shown_carries(slot, now)))
            {
                piles_now.left[index] += 1;
                continue;
            }
            // `lay_pile` rests each card one layer above the one below it.
            let height = resting.pose.position.z;
            piles_now.end = piles_now.end.max(index + 1);
            let top = &mut piles_now.top[index];
            if top[0].is_none_or(|(_, above)| height > above) {
                top[1] = top[0];
                top[0] = Some((slot, height));
            } else if top[1].is_none_or(|(_, above)| height > above) {
                top[1] = Some((slot, height));
            }
        }
        piles_now
    }

    /// Writes each pile that holds a card: its resolved element, and the side of the cards
    /// beneath its top two, which `write` does not draw. While a script plays, the side shows
    /// only the cards that have not yet left the pile, and the element's `count` says how many
    /// those are: a script that takes every card of a pile, or the top cards one after another,
    /// would otherwise leave the dark rims of cards already gone with nothing on them, a black
    /// card where the pile's top card should be.
    pub(super) fn write_piles(
        &self,
        now: &PilesNow,
        dress: &Dress<'_>,
        back: u16,
        builder: &mut FrameBuilder,
    ) {
        for (index, pile) in self.objects.piles.iter().enumerate() {
            let present = PileShown {
                count: pile.count.saturating_sub(now.left[index]),
                ..*pile
            };
            // A pile whose top card a box of the flat layer shows, as the viewer shows a pile's
            // cards, is drawn as though it had left.
            let (side, zone) = PileShown::of_index(index);
            // The phone pager draws no pile of an opponent it does not show.
            if side.is_some_and(|side| !self.layout().shows(side)) {
                continue;
            }
            if zone == ZoneName::AttractionDeck {
                if !side.is_some_and(|side| self.junkyard_covers_deck(side, now)) {
                    self.write_deck((index, &present), dress, back, builder);
                }
                continue;
            }
            let Some((slot, top)) = (pile.top)
                .map(|top| usize::from(top.0))
                .filter(|&top| !self.in_box(top))
                .and_then(|top| {
                    Some((
                        top,
                        pile.shown_top(
                            self.rest(top)?,
                            self.camera().data.card,
                            self.layout().pile.top_tolerance,
                        ),
                    ))
                })
            else {
                continue;
            };
            // A pick or a boxed tray that holds the library's top card lights the pile.
            if zone == ZoneName::Library {
                let held = (self.held.as_ref())
                    .filter(|_| self.in_tray(slot))
                    .filter(|held| {
                        matches!(
                            held.kind,
                            TrayKind::Boxes
                                | TrayKind::SingleBox
                                | TrayKind::Pick
                                | TrayKind::Surveil
                                | TrayKind::Scry
                                | TrayKind::Stacked
                                | TrayKind::Choice
                                | TrayKind::Owned
                        )
                    })
                    .map(|held| held.symbol);
                let which = side.map_or(0, Side::index);
                let card = builder.card();
                let tuning = &self.data().own.pile_glow;
                (self.scry_glow).write(tuning, which, (top, card), (held, dress.now), builder);
            }
            if self.layout().style.show_pile_sides {
                write_side(
                    builder,
                    (self.layout(), self.camera()),
                    &present,
                    facing(self.layout(), side),
                );
            }
            // A pile writes no element over its top card while a prompt holds that card up in
            // its tray, or once it has left the pile: a press, and the checks that ask what a
            // press reaches, must reach the card there.
            if self.in_tray(slot) || !self.lies_in(slot, side, zone) {
                continue;
            }
            let element = builder.resolved(
                &dress.pile_names[index],
                Resolved {
                    id: ElementId(PILE_IDS + u32::try_from(index).expect("a few pile slots")),
                    parent: u32::MAX,
                    role: Role::Pile,
                    name: NameRef::default(),
                    place: pile_place(side, zone).into(),
                    pose: Some(top),
                    corners: self.camera().card_corners(top.transform()),
                    depth: self.camera().depth(top.position),
                    opacity: 1.0,
                    clip: None,
                    interactive: false,
                    state: StateBits(
                        u32::from(dress.focused_pile == Some(index)) * StateBits::FOCUSED,
                    ),
                    face: None,
                    count: present.count as u64,
                    annotations: Default::default(),
                },
            );
            builder.look(
                ElementLook {
                    element,
                    background: None,
                    border: None,
                    radius: size::CARD_RADIUS,
                    color: [0; 4],
                    text: kit_ui::element::Style::default().text,
                },
                &[],
                &[],
            );
            if let Some(side) = side.filter(|_| zone == ZoneName::Junkyard) {
                self.write_deck_count((side, top), now, dress, builder);
            }
        }
    }
}

impl Table {
    /// Whether the card in `slot` rests in `side`'s pile of `zone`.
    fn lies_in(&self, slot: usize, side: Option<Side>, zone: ZoneName) -> bool {
        let object = self.objects.cards.get(slot).copied().flatten();
        object.is_some_and(|object| object.place == pile_place(side, zone))
    }
}
