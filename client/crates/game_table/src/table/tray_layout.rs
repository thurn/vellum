//! Where the cards a prompt holds up lie (docs/vellum-3d.md, "Objects and placement"): a port of
//! the web interface's `laidOut` (`ui/src/stage/tray.ts`). One pile is laid out in rows about the
//! middle of the space, as many as it takes. Two are boxes side by side, each a row as long as
//! the tray holds cards, so that a box keeps its place whatever is moved between them, or on a
//! phone, which is too narrow for that, one box over the other (`TraySpace::second`). Two kinds
//! of split are laid out apart from that, as the web lays them out:
//!
//! - Cards picked out of the library from among the rest (`TrayKind::Fan`, the web's `picks`)
//!   lie in one overlapping fan of full-size cards in the order they were dealt, as Arena's
//!   "Choose Two" browser has them, with no boxes; the prompt's marks say which are picked.
//!   A pick from a library (`TrayKind::RevealPick`) lies in the same fan. Where the cards do
//!   not fit, the fan scrolls and stacks the cards scrolled past an end at that end, as
//!   Arena's search browser does (`0VsYGs88NXA 26:50`).
//! - Cards put back from the hand onto the library (`TrayKind::PutBack`) lie as the hand and the
//!   library do: the library face down at the left with the cards put on it fanned down its
//!   face, and the hand fanned at the right. Each pile still has a box where a card let go lands
//!   in it, drawn with no edges.
//! - Cards separated into two piles (`TrayKind::Stacked`), and two piles of which a player
//!   chooses one (`TrayKind::Choice`), lie as `piles` says. A pile can lie face down.
//!
//! The web lays a tray out on its 1600 by 900 stage, in the space `desktopTray`
//! (`ui/src/stage/desktop.ts`) gives. Here the same space is measured in stage pixels of a stage
//! as tall as the window, with bounds from the layout profile. Each card is placed relative
//! to the camera, so that the tray keeps its size and place on screen at any window shape.
//!
//! The phone's tray takes its bands from the layout profile. The toolkit fits the
//! cards and provides the viewport for rows and columns that scroll.

use glam::{Quat, Vec2};
use std::ops::Range;
use vellum_protocol::protocol::ObjectId;

use super::Camera;
use super::scry_glow::PileSymbol;
use kit_base::data::Card;
use kit_base::data::profiles::TrayTuning;
use kit_base::pose::Pose;
use kit_space::arrange::Grid;
use kit_space::arrange::screen::{ScreenFit, ScreenGroup, ScreenLayout, ScreenView};
use kit_ui::input::{Rect, Size};

mod landing;
mod piles;
mod put_back;
mod scry;

pub use landing::landing;
pub use piles::ChooseAt;
use put_back::put_back;

/// The space a layout gives a tray and the sizes it lays one out at, in stage pixels of a stage
/// `stage_height` tall and as wide as the window's shape makes it, as the web's `TraySpace`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraySpace {
    pub stage_height: f32,
    /// The top of the space, and how tall it is.
    pub y: f32,
    pub height: f32,
    /// How tall the button of each pile of a `TrayKind::Choice` is, in logical points.
    pub choose_button: f32,
    /// How far across the stage the space reaches.
    pub across: Across,
    /// Where the second of two piles lies.
    pub second: SecondPile,
    /// A separate band for picks that fit in one full-size row.
    pub(crate) pick: Option<Rect>,
    /// The widest and the narrowest a card is drawn.
    pub most: f32,
    pub least: f32,
    /// Between two cards, and between a box's edge and its cards.
    pub gap: f32,
    /// The spacing overlapped cards prefer in the phone profile, in stage pixels. A fan goes
    /// below it, down to a press target, before it hides cards in its end stacks.
    pub least_step: f32,
    /// The minimum press square, in logical points.
    pub grid_target: f32,
    /// The strip over a box's cards that says what the pile is.
    pub heading: f32,
    pub tuning: TrayTuning,
    /// The card the tray holds up, whose shape sets how tall a card of a given width is.
    pub card: Card,
    /// How far in from the stage's left and right edges the window's safe area begins, in stage
    /// pixels. A tray about the middle keeps its space, its boxes and its cards inside it.
    pub safe: (f32, f32),
}

impl TraySpace {
    /// The space on a window of `size`, in logical points of the window, and how many logical
    /// points a stage pixel is.
    #[must_use]
    pub fn on_window(&self, size: Size) -> (Rect, f32) {
        let per_point = self.stage_height / size.height;
        let press = self.grid_target * per_point;
        let (left, wide) = across(self, size.width * per_point, press);
        let rect = Rect {
            x: left / per_point,
            y: self.y / per_point,
            width: wide / per_point,
            height: self.height / per_point,
        };
        (rect, 1.0 / per_point)
    }
}

/// How far across the stage a tray's space reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Across {
    /// About the stage's middle, as the web's `desktopTray` gives it: at most `half_most` either
    /// side of the middle, and its right edge at least `stack_side` from the stage's right edge,
    /// clear of the stack (`middle - fromMiddle(150)` and `STACK.x - 16 - middle`).
    Middle { half_most: f32, stack_side: f32 },
    /// Between fixed edges of the stage, as the web's `phoneTray` gives it: the phone's column.
    Column { left: f32, width: f32 },
}

/// Where a layout puts the second of two piles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SecondPile {
    /// In the space of the first, as on the desktop. The piles of `TrayKind::Stacked` and
    /// `TrayKind::Choice` reach `piles_height` down from the space's top, clear of the viewer's
    /// step stops.
    Shared { piles_height: f32 },
    /// In a band of its own under the first (the web's `TraySpace.second`): a phone is too narrow
    /// for two boxes side by side.
    Own(Second),
}

/// The band of the stage the second of two piles lies in, across the same width as the first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Second {
    pub y: f32,
    pub height: f32,
}

/// How a tray of piles is laid out, as the web's `Tray.picks` and `Tray.putBack` say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TrayKind {
    /// Each pile in a box of its own, side by side (one pile lays out in unboxed rows).
    #[default]
    Boxes,
    /// A single row or grid of cards the player can pick.
    Pick,
    /// One scrolling fan of full-size cards, regardless of the number revealed: a pick from a
    /// library, or of cards revealed from one.
    RevealPick,
    /// A hand looked at before a choice from a list: the fan of `RevealPick`, always in the
    /// ordinary tray, because the list lies where a small pick's lower band is.
    Look,
    /// The same hand above a searchable list of card names: a shorter row at the top of the
    /// tray, so that the list fits under it.
    LookOverList,
    /// One pile in a single centred box (a split whose other pile is closed and empty).
    SingleBox,
    /// Surveilled cards are sorted between a graveyard and a library with a visible card back.
    Surveil,
    /// The first pile's cards picked out of the second's, which stay in the library: every card
    /// in one fan, in `order`, the order they were dealt in, kept from the tray up before so
    /// that a card clicked stays where it lies.
    Fan { order: Vec<ObjectId> },
    /// The second pile's cards put back from the hand onto the library, the first pile.
    PutBack,
    /// A scry's bottom pile, then its top pile, in one row with the library's card back
    /// between them (`scry`).
    Scry,
    /// The first pile in a box over the second's (`piles`).
    Stacked,
    /// Two piles of which the player chooses one, each over the room for its label and button
    /// (`piles`).
    Choice,
    /// A pick's cards in one box for each player whose they are, even where only one has any.
    /// A click picks a card, and none is carried between the boxes.
    Owned,
}

/// Which side of a pile's cards shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Turned {
    /// Their faces.
    #[default]
    Up,
    /// Their backs, in a pile the player may take them out of again, so that each card still
    /// takes the pointer.
    Down,
    /// Their backs, in a pile the player cannot change.
    DownClosed,
}

/// The cards a prompt holds up: one or two piles, each its cards' slots in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub piles: Vec<Vec<ObjectId>>,
    /// How many cards each pile of two is laid out for, where the prompt says it must come to
    /// hold so many, as the web's `Heap.room`. A pile with none here is laid out for every card
    /// the tray holds, so that its box keeps its place whatever is moved between the piles.
    pub rooms: Vec<Option<usize>>,
    pub kind: TrayKind,
    /// What the library the cards come from shows over it meanwhile.
    pub symbol: PileSymbol,
    /// Which side of each pile's cards shows. A pile with none here lies face up.
    pub turned: Vec<Turned>,
}

impl Held {
    /// Which side of the card in `slot` shows, where a pile holds it.
    #[must_use]
    pub fn turned(&self, slot: usize) -> Option<Turned> {
        let holds = |pile: &Vec<ObjectId>| pile.iter().any(|card| usize::from(card.0) == slot);
        let pile = self.piles.iter().position(holds)?;
        Some(self.turned.get(pile).copied().unwrap_or_default())
    }
}

/// Where the cards of a tray lie, seen through the camera: one pose for each card, by slot, in
/// the order of the piles and then of their cards; and, for a put-back, each card back the
/// library is drawn with, the deepest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrayPoses {
    pub cards: Vec<(ObjectId, Pose)>,
    pub library: Vec<Pose>,
    pub(super) arrangement: TrayArrangement,
}

/// The fitted tray and the outer areas where the game accepts drops.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct TrayArrangement {
    pub grids: Vec<TrayGrid>,
    pub boxes: Vec<Rect>,
    library: Option<Rect>,
    column: Vec<f32>,
    /// For a scry, the middle of each place in its row from left to right, the back's among
    /// them, in stage pixels of the row's content.
    pub(super) row: Vec<f32>,
}

/// A grid's viewport and its cards in `TrayPoses::cards`, in logical points.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TrayGrid {
    pub cards: Range<usize>,
    pub view: ScreenView,
    pub name: String,
    pub labels: Vec<String>,
    /// The item of `view` that each card of `cards` is, where they differ: a fan is laid out
    /// in the dealt order and its cards are kept in pile order. Empty when card `i` is item `i`.
    items: Vec<usize>,
}

impl TrayGrid {
    /// The item of `view` that the grid's card `index` is.
    fn item(&self, index: usize) -> usize {
        self.items.get(index).copied().unwrap_or(index)
    }

    /// Where the grid's card `index`, laid at `pose`, shows at the current scroll
    /// (`ScreenView::pose_of`).
    pub fn pose_of(&self, camera: &Camera, index: usize, pose: Pose) -> Pose {
        self.view
            .pose_of(camera, self.item(index), pose, DEPTH_STEP)
    }

    /// Where the grid's card `index`, laid at `pose`, would show if the grid were scrolled to
    /// `offset` (`ScreenView::pose_of`), without scrolling it.
    pub fn pose_scrolled_to(&self, camera: &Camera, index: usize, pose: Pose, offset: f32) -> Pose {
        let mut view = self.view.clone();
        view.scroll_to(offset);
        view.pose_of(camera, self.item(index), pose, DEPTH_STEP)
    }

    /// Whether the grid's card `index` lies under the top of the stack at an end of a fan
    /// (`ScreenView::tucked`).
    pub fn tucked(&self, index: usize) -> bool {
        self.view.tucked(self.item(index))
    }

    /// Whether nothing of the grid's card `index` shows under the top of the stack at an end of
    /// a fan (`ScreenView::buried`).
    pub fn buried(&self, index: usize) -> bool {
        self.view.buried(self.item(index))
    }
}

/// A tray laid out on the stage, as the web's `Laid`: where each card lies, in the order of the
/// piles and then of their cards; the box of each pile of a tray of two, where a card let go
/// lands in it; and for a put-back, where the library is drawn and the top edge of each place
/// in its column, the deepest first, as many as the library's pile can come to hold.
struct Laid {
    spots: Vec<Spot>,
    /// The outer drop areas in stage pixels until `laid_out` converts them to logical points.
    boxes: Vec<Rect>,
    library: Option<Rect>,
    /// Where a scry's library back lies in its row, where it is drawn among the cards.
    library_spot: Option<Spot>,
    column: Vec<f32>,
    row: Vec<f32>,
    grids: Vec<ScreenLayout>,
    /// The item of its grid's layout that each spot is, where the spots are not in the
    /// layout's order (`TrayGrid::items`). Empty when spot `i` is item `i`.
    items: Vec<usize>,
}

impl Laid {
    fn of(spots: Vec<Spot>, boxes: Vec<Rect>) -> Self {
        Self {
            spots,
            boxes,
            library: None,
            library_spot: None,
            column: Vec::new(),
            row: Vec::new(),
            grids: Vec::new(),
            items: Vec::new(),
        }
    }
}

/// A card's place on the stage: its top left corner, its width, how far it is turned clockwise
/// in degrees, and where it comes in the order the cards are drawn, the deepest first.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    x: f32,
    y: f32,
    width: f32,
    turn: f32,
    drawn: usize,
}

/// The space's left edge and width on a stage `stage_width` wide, where a press target is
/// `press` stage pixels.
///
/// About the middle, the space keeps clear of the stack on the right and stays as far from the
/// left edge. A window much taller than it is wide makes a stage so narrow that those two margins
/// leave too little between them, or nothing: at 1024 by 1440 points the stage is 640 pixels
/// wide and the stack's 332 take more than half of it. There the space keeps at least
/// `TraySpace::least_wide` across, a gap in from the stage's edges: it gives up the left margin
/// first, keeping clear of the stack, and reaches over the stack only as far as it must.
fn across(space: &TraySpace, stage_width: f32, press: f32) -> (f32, f32) {
    match space.across {
        Across::Middle {
            half_most,
            stack_side,
        } => {
            let middle = stage_width / 2.0;
            let half = half_most.min(middle - stack_side).max(0.0);
            let (left_edge, right_edge) = space.safe_edges(stage_width);
            let least = space
                .least_wide(press)
                .min(2.0 * half_most)
                .min(right_edge - left_edge)
                .max(0.0);
            let (left, right) = (
                (middle - half).max(left_edge),
                (middle + half).min(right_edge),
            );
            if right - left >= least {
                return (left, (right - left).max(0.0));
            }
            let right = (stage_width - stack_side)
                .max(left_edge + least)
                .min(right_edge);
            (right - least, least)
        }
        Across::Column { left, width } => (left, width),
    }
}

impl TraySpace {
    /// The narrowest a space about the middle is laid out: two piles side by side, each a box
    /// round a card at its narrowest with a press target of the other pile's beside it, so that
    /// both piles keep a place to let a card go and each card can be pressed.
    fn least_wide(&self, press: f32) -> f32 {
        // Each box has a gap inside either side, and one gap lies between the boxes, as
        // `ScreenFit::side_by_side` lays them out.
        let one = self.least + press + 2.0 * self.gap;
        2.0 * one + self.gap
    }

    /// The leftmost and rightmost a tray about the middle reaches on a stage `stage_width` wide:
    /// a gap in from the edges of the window's safe area.
    fn safe_edges(&self, stage_width: f32) -> (f32, f32) {
        let edge = self.gap.max(0.0);
        (
            self.safe.0.max(0.0) + edge,
            stage_width - self.safe.1.max(0.0) - edge,
        )
    }

    /// The band the second of two piles has to itself, if the layout gives it one.
    #[must_use]
    pub fn second_band(&self) -> Option<Second> {
        match self.second {
            SecondPile::Own(second) => Some(second),
            SecondPile::Shared { .. } => None,
        }
    }

    fn press(&self) -> f32 {
        self.grid_target + 0.01 // scene-literals: 0.01 covers rounding when projecting the tray.
    }

    fn fit(&self) -> ScreenFit {
        ScreenFit {
            aspect: self.card.height / self.card.width,
            most: self.most,
            least: self.least,
            gap: self.gap,
            press: self.press().max(self.least_step),
            target: self.press(),
        }
    }

    fn region(&self, (left, wide): (f32, f32)) -> Rect {
        Rect {
            x: left,
            y: self.y,
            width: wide.max(0.0),
            height: self.height.max(0.0),
        }
    }
}

impl Laid {
    fn from_grid(layout: ScreenLayout) -> Self {
        let mut laid = Self::of(Vec::with_capacity(layout.items.len()), Vec::new());
        laid.grid(layout);
        laid
    }

    fn grid(&mut self, layout: ScreenLayout) {
        let start = self.spots.len();
        self.spots
            .extend(layout.items.iter().enumerate().map(|(index, item)| Spot {
                x: item.rect.x,
                y: item.rect.y,
                width: item.rect.width,
                turn: item.turn,
                drawn: start + index,
            }));
        self.grids.push(layout);
    }

    fn into_arrangement(self, units_per_point: f32) -> TrayArrangement {
        let mut start = 0;
        let grids = self
            .grids
            .into_iter()
            .map(|layout| {
                let end = start + layout.items.len();
                let grid = TrayGrid {
                    items: self.items.get(start..end).map_or_default(<[_]>::to_vec),
                    cards: start..end,
                    view: layout.view(units_per_point),
                    name: String::new(),
                    labels: Vec::new(),
                };
                start = end;
                grid
            })
            .collect();
        TrayArrangement {
            grids,
            boxes: self.boxes,
            library: self.library,
            column: self.column,
            row: self.row,
        }
    }
}

/// The dealt order sets the placement and draw order. The result follows pile order.
fn fan(piles: &[Vec<ObjectId>], order: &[ObjectId], space: &TraySpace, span: (f32, f32)) -> Laid {
    let layout =
        space
            .fit()
            .scrolling_fan(order.len(), space.region(span), space.tuning.fan.into());
    let mut laid = Laid::from_grid(layout);
    laid.items = dealt_indices(piles, order);
    laid.spots = laid.items.iter().map(|&index| laid.spots[index]).collect();
    laid
}

/// The index in `order` of each card of `piles`, in the piles' order.
fn dealt_indices(piles: &[Vec<ObjectId>], order: &[ObjectId]) -> Vec<usize> {
    (piles.iter().flatten())
        .map(|card| order.iter().position(|dealt| dealt == card).unwrap_or(0))
        .collect()
}

/// The room each pile of `held` is laid out for: what it must come to hold, or all the tray holds.
fn rooms_of(held: &Held) -> Vec<usize> {
    let total = held.piles.iter().map(Vec::len).sum();
    (0..held.piles.len())
        .map(|i| held.rooms.get(i).copied().flatten().unwrap_or(total).max(1))
        .collect()
}

/// Piles of `counts` cards laid out in `span`: one unboxed pile in rows, otherwise in boxes
/// with room for `rooms` (every card of the tray for a pile with none).
fn laid_piles(
    counts: &[usize],
    rooms: &[Option<usize>],
    space: &TraySpace,
    span: (f32, f32),
    boxed_single: bool,
    side_by_side: bool,
) -> Laid {
    if counts.len() == 1 && !boxed_single {
        return Laid::from_grid(space.fit().rows(counts[0], space.region(span)));
    }
    let total = counts.iter().sum();
    let groups: Vec<_> = counts
        .iter()
        .enumerate()
        .map(|(index, &count)| ScreenGroup {
            count,
            room: rooms.get(index).copied().flatten().unwrap_or(total),
        })
        .collect();
    let band = space.region(span);
    let second = space.second_band().filter(|_| !side_by_side);
    let second = second.map(|second| Rect {
        y: second.y,
        height: second.height.max(0.0),
        ..band
    });
    let mut laid = Laid::of(Vec::with_capacity(total), Vec::with_capacity(groups.len()));
    for group in space.fit().groups(&groups, band, second, space.heading) {
        laid.boxes.push(group.bounds);
        laid.grid(group.layout);
    }
    laid
}

/// The library's back takes space within its box even when every viewed card goes to
/// the graveyard. Keep the viewed cards' ordinary drop order and scrolling.
fn surveil(
    graveyard: usize,
    library: usize,
    space: &TraySpace,
    (span, stage_width): ((f32, f32), f32),
) -> Laid {
    let room = graveyard + library;
    let mut laid = laid_piles(
        &[graveyard, library],
        &[Some(room), Some(room + 1)],
        space,
        span,
        false,
        false,
    );
    if space.second_band().is_none() {
        // Keep the boxes clear of each other and the stack while placing the library at the center.
        let center = span.0 + span.1 / 2.0;
        let [grave, deck] = [laid.boxes[0], laid.boxes[1]];
        let right_edge = span.0 + span.1;
        let deck_left = (center - deck.width / 2.0).clamp(
            f32::min(2.0 * space.gap + grave.width, right_edge - deck.width),
            right_edge - deck.width,
        );
        let graveyard_fraction = 0.16; // scene-literals: 0.16 table-width fraction at 3SEgIYXJgdQ 7:04.7.
        // The graveyard lies left of the space, so it keeps inside the safe area on its own: a
        // window whose left edge is covered (a tablet's camera housing) moves it right.
        let safe_left = space.safe_edges(stage_width).0;
        let grave_left = (2.0 * center * graveyard_fraction - grave.width / 2.0).clamp(
            safe_left,
            (deck_left - grave.width - space.gap).max(safe_left),
        );
        for (index, (left, range)) in [(grave_left, 0..graveyard), (deck_left, graveyard..room)]
            .into_iter()
            .enumerate()
        {
            let delta = left - laid.boxes[index].x;
            laid.boxes[index].x = left;
            laid.grids[index].viewport.x += delta;
            for item in &mut laid.grids[index].items {
                item.rect.x += delta;
            }
            for spot in &mut laid.spots[range] {
                spot.x += delta;
            }
        }
    }
    let grid = &mut laid.grids[1];
    let area = grid.viewport;
    let width = area.height * space.card.width / space.card.height;
    let right = area.right() - width;
    let offset = width * 0.2; // scene-literals: 0.2 relative offset for the back behind a card.
    // Center a single reveal and its back together under Library (dozRqzCdFbc 18:16.5).
    // Keep the back in place when the card moves to Graveyard.
    if room == 1 {
        let spread = offset.min((right - area.x).max(0.0));
        let x = f32::midpoint(area.x, right - spread);
        if let Some(item) = grid.items.first_mut() {
            item.rect.x = x + spread;
            laid.spots[graveyard].x = item.rect.x;
        }
        laid.library = Some(Rect { x, width, ..area });
        return laid;
    }
    let back = grid.items.first().map_or_else(
        || f32::midpoint(area.x, right),
        |item| (item.rect.x - offset).max(area.x),
    );
    let shift = (grid.items.last().map_or(0.0, |last| right - last.rect.x)).clamp(0.0, offset);
    for (item, spot) in grid.items.iter_mut().zip(&mut laid.spots[graveyard..]) {
        item.rect.x += shift;
        spot.x += shift;
    }
    laid.library = Some(Rect {
        x: back,
        width,
        ..area
    });
    laid
}

/// `held` laid out in `space` on a stage `stage_width` wide, as the web's `laidOut`.
fn laid_out(held: &Held, mut space: TraySpace, size: Size) -> Laid {
    let (per_point, stage_width) = stage_of(&space, size);
    space.grid_target *= per_point;
    let space = &space;
    let span = across(space, stage_width, space.grid_target);
    let mut laid = match (&held.kind, held.piles.as_slice()) {
        (TrayKind::Pick, [cards]) => Laid::from_grid(
            space
                .fit()
                .rows(cards.len(), pick_region(space, span, cards.len())),
        ),
        (TrayKind::PutBack, [_, _]) => put_back(held, space, span),
        (TrayKind::Scry, [_, _]) => scry::scry(held, space, span),
        (TrayKind::Stacked, [first, second]) => {
            piles::stacked([first.len(), second.len()], space, span)
        }
        (TrayKind::Choice, [first, second]) => {
            piles::choice([first.len(), second.len()], space, (span, per_point))
        }
        (TrayKind::Surveil, [graveyard, library]) => {
            surveil(graveyard.len(), library.len(), space, (span, stage_width))
        }
        (TrayKind::Fan { order }, _) => fan(&held.piles, order, space, span),
        (TrayKind::RevealPick, [cards]) => Laid::from_grid(space.fit().scrolling_fan(
            cards.len(),
            pick_region(space, span, cards.len()),
            space.tuning.fan.into(),
        )),
        (TrayKind::Look, [cards]) => Laid::from_grid(space.fit().scrolling_fan(
            cards.len(),
            space.region(span),
            space.tuning.fan.into(),
        )),
        (TrayKind::LookOverList, [cards]) => {
            let mut region = space.region(span);
            let min_height = (space.grid_target + 1.0) / (space.card.width / space.card.height)
                + 2.0 * space.gap;
            region.height = (region.height * 0.45).max(min_height.min(region.height)); // scene-literals: 0.45 of the tray for the hand, the rest for the list.
            Laid::from_grid(
                space
                    .fit()
                    .scrolling_fan(cards.len(), region, space.tuning.fan.into()),
            )
        }
        (kind, _) => {
            let counts: Vec<usize> = held.piles.iter().map(Vec::len).collect();
            let boxed = matches!(kind, TrayKind::SingleBox | TrayKind::Owned);
            let beside = *kind == TrayKind::Owned;
            laid_piles(&counts, &held.rooms, space, span, boxed, beside)
        }
    };
    for area in &mut laid.boxes {
        area.x /= per_point;
        area.y /= per_point;
        area.width /= per_point;
        area.height /= per_point;
    }
    laid
}

/// Where a pick of `count` cards lies: the space's pick band, centred in the safe area, when
/// the cards fit side by side in it, and otherwise the tray's span.
fn pick_region(space: &TraySpace, span: (f32, f32), count: usize) -> Rect {
    (space.pick)
        .filter(|band| count <= Grid::fitting_columns(band.width, space.most, space.gap))
        .unwrap_or_else(|| space.region(span))
}

/// Stage pixels per logical point of a window `size`, and the width of the stage it shows.
fn stage_of(space: &TraySpace, size: Size) -> (f32, f32) {
    let per_point = space.stage_height / size.height;
    (per_point, size.width * per_point)
}

/// The part of a window `size` that `space` gives a prompt's tray, in logical points: the
/// space's band of the stage, as wide as it may reach about the middle, as the web's
/// `desktopTray` gives it.
#[must_use]
pub fn tray_area(space: TraySpace, size: Size) -> Rect {
    space.on_window(size).0
}

/// The box of each pile of `held`, laid out in `space`, on a window `size`, in logical points,
/// as the web's `TrayUnder` draws them: none for a tray of one pile or a fan.
#[must_use]
pub fn tray_boxes(held: &Held, space: TraySpace, size: Size) -> Vec<Rect> {
    laid_out(held, space, size).boxes
}

/// How far down a window `size` the cards of `held` reach, in logical points: what words or a
/// list shown under them starts below. None for a tray with no cards.
#[must_use]
pub fn tray_bottom(held: &Held, space: TraySpace, size: Size) -> Option<f32> {
    let (per_point, _) = stage_of(&space, size);
    (laid_out(held, space, size).spots.iter())
        .map(|spot| (spot.y + space.fit().size(spot.width).y) / per_point)
        .max_by(f32::total_cmp)
}

/// The pose, seen through `camera`, of a card at `area`'s top left corner and `area.width`
/// wide, turned `turn` degrees clockwise, `depth` millimetres in front of the eye.
fn screen_pose(
    camera: &Camera,
    space: &TraySpace,
    stage_width: f32,
    (x, y, width): (f32, f32, f32),
    turn: f32,
    depth: f32,
) -> Pose {
    let height = space.fit().size(width).y;
    let centre = Vec2::new(x + width / 2.0, y + height / 2.0);
    let ndc = Vec2::new(
        centre.x / stage_width * 2.0 - 1.0,
        1.0 - centre.y / space.stage_height * 2.0,
    );
    // Turning about the camera's z, which points at the viewer, turns a card counterclockwise.
    let rotation = Quat::from_rotation_z(-turn.to_radians());
    camera.screen_pose(ndc, depth, rotation, height / space.stage_height)
}

/// How many millimetres nearer the eye each card of a tray lies than the card drawn before it.
const DEPTH_STEP: f32 = 1.0;

/// Where each card of `laid` lies, seen through `camera`; a card drawn later lies nearer the eye.
#[expect(clippy::cast_precision_loss, reason = "a tray holds a few dozen cards")]
fn poses(laid: &Laid, space: &TraySpace, stage_width: f32, camera: &Camera) -> Vec<Pose> {
    (laid.spots.iter())
        .map(|spot| {
            let depth = space.tuning.depth - DEPTH_STEP * spot.drawn as f32;
            let at = (spot.x, spot.y, spot.width);
            screen_pose(camera, space, stage_width, at, spot.turn, depth)
        })
        .collect()
}

/// Where each card of `piles`, one pile or two, each its cards in order, lies held up in
/// `space`, seen through `camera`: one pose for each card, in the order of the piles and then
/// of their cards. Each is face up and faces the camera; a later card lies nearer the eye.
/// Each of two piles is laid out in a box with room for the cards it holds.
#[must_use]
pub fn tray<T>(piles: &[&[T]], mut space: TraySpace, camera: &Camera) -> Vec<Pose> {
    let (per_point, stage_width) = stage_of(&space, camera.window.size);
    space.grid_target *= per_point;
    let counts: Vec<usize> = piles.iter().map(|pile| pile.len()).collect();
    let rooms: Vec<Option<usize>> = counts.iter().copied().map(Some).collect();
    let span = across(&space, stage_width, space.grid_target);
    let laid = laid_piles(&counts, &rooms, &space, span, false, false);
    poses(&laid, &space, stage_width, camera)
}

/// Where each card of `held` lies held up in `space`, seen through `camera`, and each card back
/// a put-back's library is drawn with: as many as `deck_backs`, each `deck_offset` stage pixels
/// from the one over it, so that the library's edge shows as a deck's does (the web's `Library`
/// in `ui/src/stage/Tray.tsx`), all behind the cards of the tray.
#[must_use]
pub fn tray_poses(held: &Held, space: TraySpace, camera: &Camera) -> TrayPoses {
    let (per_point, stage_width) = stage_of(&space, camera.window.size);
    let laid = laid_out(held, space, camera.window.size);
    let mut cards: Vec<_> = (held.piles.iter().flatten().copied())
        .zip(poses(&laid, &space, stage_width, camera))
        .collect();
    let turned = (held.piles.iter().enumerate()).flat_map(|(index, pile)| {
        let turned = held.turned.get(index).copied().unwrap_or_default();
        pile.iter().map(move |_| turned)
    });
    for ((_, pose), turned) in cards.iter_mut().zip(turned) {
        pose.turn = if turned == Turned::Up { 0.0 } else { 1.0 };
    }
    let backs = if held.kind == TrayKind::Surveil {
        1
    } else {
        space.tuning.put_back.deck_backs
    };
    // A scry's back lies in its row, turned as its place there is and drawn among the cards:
    // its deck's deeper backs lie less than a millimetre apart, in front of the card before it.
    let (turn, front, apart) = laid.library_spot.map_or(
        (0.0, space.tuning.depth + 1.0, 1.0),
        #[expect(clippy::cast_precision_loss, reason = "a tray holds a few dozen cards")]
        |spot| {
            let backs = space.tuning.put_back.deck_backs.max(1) as f32;
            (
                spot.turn,
                space.tuning.depth - spot.drawn as f32,
                0.9 / backs, // scene-literals: 0.9 mm keeps a deck's backs before the card behind.
            )
        },
    );
    let library = (laid.library.into_iter())
        .flat_map(|area| {
            (0..backs).map(move |index| {
                let under = if held.kind == TrayKind::Surveil {
                    0.0
                } else {
                    space.tuning.put_back.steps_under(index)
                };
                let offset = space.tuning.put_back.deck_offset * under;
                let at = (area.x + offset.x, area.y + offset.y, area.width);
                let depth = front + under * apart;
                screen_pose(camera, &space, stage_width, at, turn, depth)
            })
        })
        .collect();
    let mut arrangement = laid.into_arrangement(per_point);
    for (index, grid) in arrangement.grids.iter_mut().enumerate() {
        grid.name = format!("tray grid {}", index + 1);
        grid.labels = cards[grid.cards.clone()]
            .iter()
            .map(|(slot, _)| format!("card box #{}", slot.0))
            .collect();
    }
    TrayPoses {
        cards,
        library,
        arrangement,
    }
}
