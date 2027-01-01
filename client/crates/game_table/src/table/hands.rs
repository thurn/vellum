//! The cards in each player's hand and the region the camera gives their fan.

use glam::{Quat, Vec2};
use kit_base::data::presentation::Jolt;
use kit_base::pose::Pose;
use kit_frame::frame::picking::Area;
use kit_space::arrange::{
    CentredFan, Container, Fan, Group as Kind, Item, Limits, Policy, Region, Solved, arrange,
};
use vellum_protocol::protocol::{ObjectView, Side, ZoneName};

use super::pile;
use super::place::{BESIDE_HAND, Placement, Rest, in_hand_fan, turn};
use super::{Camera, Group, HandData, Layout, PileShown, Place, RowWindow, TableShape};

pub(super) fn hand(
    placement: &mut Placement,
    objects: &[&ObjectView],
    (side, scroll): (Side, usize),
    layout: &Layout,
    camera: &Camera,
    cache: Option<&mut HandFits>,
) {
    let data = layout.region(side).hand;
    fan(
        placement,
        objects,
        (side, scroll),
        (data, layout, camera),
        cache,
    );
}

/// Places the members of `group`, a hand the phone pager hides, that it draws all the same
/// (`Layout::shows_member`): the focused opponent's command zone cards. It lays them in a fan of
/// their own, so that no gap stands where the hidden cards rest, each at least as wide as a press needs on its own: the phone's
/// touch target less the press margin around a table card (`kit_scene::hit`), so the fan stands
/// clear of other targets by that margin. Upright, the fan stands in the badge strip a margin
/// right of the last badge, its top level with theirs. On a landscape phone the strip is shorter
/// than a card and the rows begin just below it, and with five opponents the badges fill the
/// strip, so there the fan stands in the column of the opponent's piles instead, its left edge
/// level with their library's and its top two press margins below it.
pub(super) fn command_fan(
    placement: &mut Placement,
    members: &[&ObjectView],
    group: Group,
    layout: &Layout,
    camera: &Camera,
) {
    let (Some(pager), Group::Hand(side)) = (layout.pager, group) else {
        return;
    };
    if layout.shows_group(group) {
        return;
    }
    let objects: Vec<&ObjectView> = (members.iter().copied())
        .filter(|object| layout.shows_member(group, object))
        .collect();
    if objects.is_empty() {
        return;
    }
    let region = layout.region(side);
    let mut data = region.hand;
    let card = camera.data.card;
    let width = camera.window.size.height * data.height * card.width / card.height;
    let margin = kit_scene::hit::PRESS_MARGIN;
    // A point to spare, as a card laid at exactly the size can measure a hair under it.
    let least = layout.target - 2.0 * margin + 1.0;
    if width > 0.0 && width < least {
        data.height *= least / width;
    }
    // Two commanders would cover each other at a hand's spacing, so these stand side by side.
    data.spacing = data.spacing.max(1.0 + 2.0 * margin / width.max(least));
    data.room = data.room.max(data.spacing * (objects.len() - 1) as f32);
    fan(placement, &objects, (side, 0), (data, layout, camera), None);
    let rest = |placement: &Placement, object: &ObjectView| placement.get(object.slot).copied();
    let corners = (objects.iter())
        .filter_map(|object| rest(placement, object))
        .flat_map(|rest| camera.card_box(&rest.pose).0);
    let (low, high) = corners.fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(low, high), corner| (low.min(corner), high.max(corner)),
    );
    if !low.is_finite() {
        return;
    }
    let badges = pager.badges.as_slice().iter().filter(|b| b.width > 0.0);
    let (top, after) = badges.fold((f32::INFINITY, f32::NEG_INFINITY), |(top, after), b| {
        (top.min(b.y), after.max(b.right()))
    });
    let left = after + pager.gap.max(margin);
    let window = camera.window.size;
    let in_strip = window.height > window.width && left + (high.x - low.x) + margin <= pager.end;
    let to = if in_strip && top.is_finite() {
        Vec2::new(left, top)
    } else {
        let library = camera.on_table(region.piles[0]).extend(0.0);
        let centre = camera.to_screen(library);
        let points = region.pile_scale * camera.points_per_millimetre(library);
        let half = 0.5 * points * Vec2::new(card.width, card.height);
        centre + Vec2::new(-half.x, half.y + 2.0 * margin)
    };
    for object in &objects {
        if let Some(mut moved) = rest(placement, object) {
            camera.move_in_screen(&mut moved.pose, to - low);
            placement.set(object.slot, moved);
        }
    }
}

/// The extra space between the cards in a hand and the cards it shows from other zones after
/// them, as a share of the fan's spacing. MTG Arena leaves about a card's width there, so the
/// cards a player may cast from their graveyard or exile stand apart from their hand
/// (`MnhyzykajXw` at 31:30: Forest and Wasteland from the graveyard stand that far right of
/// Willowrush Verge).
const AWAY_GAP: f32 = 1.0;

/// Places `objects` in `side`'s hand fan, laid out from `data`. The cards from other zones,
/// which follow the hand's own cards in `objects`, stand `AWAY_GAP` apart from them.
fn fan(
    placement: &mut Placement,
    objects: &[&ObjectView],
    (side, scroll): (Side, usize),
    (mut data, layout, camera): (HandData, &Layout, &Camera),
    cache: Option<&mut HandFits>,
) {
    let count = objects.len();
    let split = split(objects, side);
    let place = Place::Card {
        zone: ZoneName::Hand,
        side,
        row: None,
    };
    let yours = side == Side::YOU;
    // A hand in a turned region hangs from the window's top edge, as the two-player table's
    // opponent's does, and one in an upright region stands at the bottom edge.
    let turned = layout.region(side).turned();
    let scroll = if yours { scroll } else { 0 };
    if layout.shape == TableShape::SharedPiles {
        data.back_left = None;
    }
    let crowded = clear_piles_beside(placement, side, &mut data, (layout, camera));
    let strip = layout.strip;
    let arrange = || {
        let mut centred = data;
        centred.back_left = None;
        let solved = fan_rests(
            (count, split),
            (yours, turned),
            centred,
            strip,
            camera,
            scroll,
        );
        if data.back_left.is_some() && covers_pile(&solved, layout, camera, placement) {
            return fan_rests((count, split), (yours, turned), data, strip, camera, scroll);
        }
        solved
    };
    let fresh;
    // The cache holds fans by their count alone, so a fan with a gap is laid afresh.
    let plain = split == 0 || split == count;
    let solved = if let Some(cache) =
        cache.filter(|_| !crowded && plain && count <= HandFits::MAX_CACHED && scroll == 0)
    {
        if cache.0.len() <= side.index() {
            cache.0.resize_with(side.index() + 1, Vec::new);
        }
        let fans = &mut cache.0[side.index()];
        if fans.len() <= count {
            fans.resize_with(count + 1, || None);
        }
        fans[count].get_or_insert_with(arrange)
    } else {
        fresh = arrange();
        &fresh
    };

    if let Some(decisions) = placement.decisions.as_mut() {
        decisions.hand[side.index()] = Some(super::place::ContainerDecision {
            items: count,
            overflow: solved.overflow,
            press_points: if yours { strip } else { 0.0 },
        });
    }
    if yours {
        let (before, after) = (solved.before, solved.after);
        placement.rows.hand = RowWindow::new(
            before,
            count - before - after,
            before + after,
            (before, after),
        );
    }
    let place_card =
        |placement: &mut Placement, object: &ObjectView, laid: &kit_space::arrange::Placed| {
            placement.set(
                object.slot,
                Rest {
                    pose: Pose {
                        turn: turn(object),
                        ..laid.pose
                    },
                    place,
                    visible: laid.in_view,
                    copies: 1,
                    overlapped: false,
                },
            );
        };
    if yours {
        for (object, laid) in objects.iter().zip(&solved.items) {
            place_card(placement, object, laid);
        }
    } else {
        // Mirror the opponent's hand across the table so newly drawn cards enter the leftmost
        // slot, matching MTG Arena's across-the-table perspective.
        for (object, laid) in objects.iter().zip(solved.items.iter().rev()) {
            place_card(placement, object, laid);
        }
    }
}

/// How many of the fan's items, in the order `fan_rests` lays them, are cards in the hand
/// before the cards from other zones and other hands (`in_hand_fan`). The opponent's fan is laid
/// in mirror order, so there those cards come first.
fn split(objects: &[&ObjectView], side: Side) -> usize {
    let count = objects.len();
    let split = (objects.iter())
        .position(|object| object.zone != ZoneName::Hand || in_hand_fan(object))
        .unwrap_or(count);
    if side == Side::YOU {
        split
    } else {
        count - split
    }
}

/// Narrows `data`'s fan so that `side`'s hand clears the piles past exile, if there are any, and
/// returns whether there are.
fn clear_piles_beside(
    placement: &Placement,
    side: Side,
    data: &mut HandData,
    (layout, camera): (&Layout, &Camera),
) -> bool {
    let Some(zone) = last_beside(placement, side) else {
        return false;
    };
    let pile = pile::fit(layout, camera, (Some(side), zone), (1, None));
    let base = pile.base.extend(0.0);
    let x = camera.to_screen(base).x;
    if layout.bands.is_none() {
        // A desktop hand can reach these piles. Bound the centred fan by the inner edge of the
        // last of them, reflecting a left-hand pile across the fan's centre for clear_right.
        let half = camera.points_per_millimetre(base) * camera.data.card.width * pile.scale * 0.5;
        let centre = camera.window.size.width * f32::midpoint(data.across, 1.0);
        let room = (centre - x).abs() - half - kit_base::tokens::space::S;
        let edge = centre + room;
        data.clear_right = Some(data.clear_right.map_or(edge, |right| right.min(edge)));
    } else if zone == ZoneName::Junkyard {
        // A phone's back row clears the third position by `back_left`, and the junkyard stands
        // past it.
        let third = camera.to_screen(camera.on_table(layout.region(side).piles[2]).extend(0.0));
        data.back_left = data.back_left.map(|left| left + (x - third.x).max(0.0));
    }
    true
}

/// The pile of `side` farthest along past its exile pile, if there is one. The junkyard keeps its
/// place while the deck has cards, so the hand does not move as the first card goes there.
fn last_beside(placement: &Placement, side: Side) -> Option<ZoneName> {
    let holds = |zone| placement.piles[PileShown::index(Some(side), zone)].count > 0;
    if holds(ZoneName::Junkyard) || holds(ZoneName::AttractionDeck) {
        Some(ZoneName::Junkyard)
    } else {
        holds(ZoneName::Ante).then_some(ZoneName::Ante)
    }
}

/// The phone's piles need a press point even when the back row rises into their strip.
fn covers_pile(fan: &Solved, layout: &Layout, camera: &Camera, placement: &Placement) -> bool {
    let side = Some(Side::YOU);
    let ordinary = [ZoneName::Library, ZoneName::Graveyard, ZoneName::Exile];
    let mut centres = (ordinary.into_iter())
        .zip(layout.region(Side::YOU).piles)
        .filter(|(zone, _)| layout.pile_visible(*zone))
        .map(|(_, anchor)| camera.on_table(anchor))
        .chain(BESIDE_HAND.into_iter().filter_map(|zone| {
            let pile = placement.piles[PileShown::index(side, zone)];
            (pile.count > 0).then_some(pile.base)
        }))
        .map(|base| camera.to_screen(base.extend(0.0)));
    centres.any(|centre| {
        fan.items.iter().filter(|card| card.in_view).any(|card| {
            let corners = camera.card_corners(card.pose.transform());
            Area::Quad(corners, None).contains(centre)
        })
    })
}

/// Fan layouts by side and card count in a single script, whose camera and hand regions stay
/// fixed.
#[derive(Default)]
pub struct HandFits(Vec<Vec<Option<Solved>>>);

impl HandFits {
    const MAX_CACHED: usize = 32;
}

/// The rests of a fan of `count` cards, the first `split` of them one group and the rest
/// another, `AWAY_GAP` apart.
fn fan_rests(
    (count, split): (usize, usize),
    (yours, turned): (bool, bool),
    data: HandData,
    strip: f32,
    camera: &Camera,
    scroll: usize,
) -> Solved {
    let data = fit_between_edges(data, camera);
    let anchor = camera.screen_pose(
        Vec2::new(data.across, data.edge),
        data.depth,
        Quat::IDENTITY,
        0.5,
    );
    let units = anchor.scale * camera.data.card.height;
    let window = camera.window.size;
    // A crowded row can spread wider than the preferred span to leave every card pressable.
    // Bound the solver's room at the dock so the extra spacing cannot put cards under its buttons.
    let width = if let Some(clear_right) = data.clear_right {
        let centre = window.width * f32::midpoint(data.across, 1.0);
        let left = camera.window.safe_area.left;
        let right = clear_right.min(window.width - camera.window.safe_area.right);
        let max_half = (centre - left).min(right - centre).max(0.0);
        2.0 * (2.0 * max_half) / window.height
    } else {
        2.0 * window.width / window.height
    };
    let region = Region {
        centre: anchor.position,
        rotation: anchor.rotation,
        size: units * Vec2::new(width, data.ceiling.min(1.0) - data.edge),
    };
    let container = Container {
        region,
        policy: Policy::Fan(Fan::Centred(CentredFan {
            height: data.height,
            radius: data.fan_radius,
            step: data.spacing,
            span: data.room,
            bias: data.bias_degrees.to_radians(),
            inverted: turned,
            depth_step: data.step_depth,
            slide_below: data.slide_below,
            group_gap: AWAY_GAP,
            // The anchor stands at `data.across`, and the fan's units are halves of the
            // window's height.
            back_left: data.back_left.map(|left| {
                (left - f32::midpoint(data.across, 1.0) * window.width) * 2.0 / window.height
            }),
        })),
        limits: Limits {
            press_points: if yours { strip } else { 0.0 },
            overlap: true,
            scroll: yours,
            ..Limits::default()
        },
    };
    // While the opening deals the hand below the screen, its rests still guide the deal.
    let pressable = yours && data.edge >= -1.0;
    let items: Vec<_> = (0..count)
        .map(|index| Item {
            key: index as u64,
            size: Vec2::new(camera.data.card.width, camera.data.card.height),
            pressable,
            group: Some(Kind {
                key: u64::from(index >= split),
                identical: None,
            }),
            under: None,
        })
        .collect();
    arrange(&container, &items, camera, scroll)
}

fn fit_between_edges(mut hand: HandData, camera: &Camera) -> HandData {
    let Some(right) = hand.clear_right else {
        return hand;
    };
    let window = camera.window;
    let left = window.safe_area.left;
    let right = right.min(window.size.width - window.safe_area.right);
    let card = camera.data.card;
    let height = window.size.height * hand.height;
    let width = height * card.width / card.height;
    if width <= 0.0 {
        return hand;
    }
    let centre = window.size.width * f32::midpoint(hand.across, 1.0);
    let half_room = (centre - left).min(right - centre).max(0.0);
    if half_room <= 0.0 {
        hand.room = 0.0;
        return hand;
    }
    // The fan turns outer cards inward around their top edges. Only the fan's bias can
    // turn a lower corner farther out, by at most the height times the sine of that bias.
    let overhang = width * 0.5 + height * hand.bias_degrees.to_radians().sin().abs();
    let available = 2.0 * (half_room - overhang) / width;
    if available >= hand.room {
        return hand;
    }
    let target_room = hand
        .room
        .min(kit_base::tokens::ratio::HAND_LEAST_CENTRED_ROOM);
    if available >= target_room {
        hand.room = available;
        return hand;
    }
    // Keep the hand centred at `hand.across` by scaling the cards and their protrusion from
    // the bottom edge down together until `target_room` fits symmetrically inside `half_room`.
    let needed_half = 0.5 * width * target_room + overhang;
    let scale = (half_room / needed_half).clamp(0.0, 1.0);
    hand.room = target_room;
    hand.height *= scale;
    if hand.edge > 0.0 {
        hand.edge = 1.0 - (1.0 - hand.edge) * scale;
    } else if hand.edge > -1.0 {
        hand.edge = -1.0 + (1.0 + hand.edge) * scale;
    }
    hand
}

/// Jolts `look`, the card in `slot` at `place`, by `jostle` when it rests in a hand, as MTG
/// Arena's hand holders (`BaseHandCardHolder`) jolt theirs when a creature's blow lands: each
/// card moves away from the middle of its hand by a random amount, drops toward the window's
/// edge, more toward the middle of the fan, and tilts away from the middle, by the sizes in
/// `jolt` (matched to Arena recording 2VW6ZzmS8U4 at about 33:48.8). A card on its way
/// somewhere, or held by the pointer, is not jolted, and the viewer's card drops no further
/// than leaves its press strip and press target inside the window's safe area. The middle of each fan is where
/// `fan_rests` anchors it in `layout` for `camera`. Allocates nothing.
pub(super) fn jostle(
    look: &mut kit_fx::effects::card::Look,
    (slot, place): (usize, Place),
    (jostle, jolt): (Option<kit_fx::effects::shake::Jostle>, &Jolt),
    (layout, camera): (&Layout, &Camera),
) {
    use kit_frame::frame::StateBits;
    let (
        Some(jostle),
        Place::Card {
            zone: ZoneName::Hand,
            side,
            ..
        },
    ) = (jostle, place)
    else {
        return;
    };
    if jostle.strength <= 0.0 || look.state & (StateBits::MOVING | StateBits::HELD) != 0 {
        return;
    }
    // The phone pager hides the hand. Its command cards sit beside the badges
    // or library, where a hand jolt would push them out of the safe area.
    if !layout.shows_group(Group::Hand(side)) {
        return;
    }
    let data = layout.region(side).hand;
    let middle = camera
        .screen_pose(
            Vec2::new(data.across, data.edge),
            data.depth,
            Quat::IDENTITY,
            0.5,
        )
        .position;
    let pose = &mut look.pose;
    let card = camera.data.card;
    let (width, height) = (card.width * pose.scale, card.height * pose.scale);
    let [right, _, _] = camera.axes();
    let across = (pose.position - middle).dot(right);
    // A card at the very middle goes whichever way its own random number says.
    let outward = if across.abs() > width * jolt.middle {
        across.signum()
    } else if jostle.random(slot, 0) < 0.5 {
        -1.0
    } else {
        1.0
    };
    let centred = (1.0 - across.abs() / (width * jolt.reach)).max(0.0);
    let between = |[least, most]: [f32; 2], k| least + (most - least) * jostle.random(slot, k);
    let lateral = between(jolt.lateral, 1) * width * outward;
    let drop = (jolt.drop + jolt.drop_middle * centred) * height;
    let roll = between(jolt.roll_degrees, 2).to_radians() * -outward;
    let s = jostle.strength;
    // A card's own up points away from its edge of the window in either hand, as the
    // opponent's fan is turned half way round.
    let up = pose.rotation * glam::Vec3::Y;
    pose.position += right * lateral * s;
    pose.rotation *= Quat::from_rotation_z(roll * s);
    let mut drop = drop * s;
    // The viewer's card keeps its press strip, and a square of the press target's size, inside
    // the window's safe area, which on the phone leaves it little room to drop.
    if side == Side::YOU {
        let top = (camera.card_box(pose).0.iter()).fold(f32::INFINITY, |top, c| top.min(c.y));
        let window = camera.window;
        let bottom = window.size.height - window.safe_area.bottom;
        let room = (bottom - top - layout.strip.max(layout.target)).max(0.0);
        let per_mm = camera.points_per_millimetre(pose.position);
        if per_mm > 0.0 {
            drop = drop.min(room / per_mm);
        }
    }
    pose.position -= up * drop;
}
