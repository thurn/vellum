//! Where a floating prompt's controls may stand: the profile's prompt slots, resolved for one
//! frame (the bar, the dock above the hand, the middle band between the creatures' rows), and
//! the choice among them of the first place that clears the table's cards.

use kit_base::data::profiles::{FloatingPrompt, Piece, SlotName};
use kit_base::geometry::Rect;
use kit_base::tokens::type_style;
use kit_scene::NodeQuery;
use kit_scene::hit::intersection;
use kit_ui::element::Element;

use crate::hud::HudIn;
use crate::hud::phase::{clear_of_shared_piles, phase_box};
use crate::hud::placement_scene::{Group, PlacementScene, inset, rect};
use game_table::words::Words;

/// How far, in logical points, a stacked control's place may reach into a table card (the
/// interface check's `SLACK` in `kit_probe`).
pub(super) const PICK_SLACK: f32 = 1.0;

/// How many places `PromptSlots::stacked_middles` lists.
pub(super) const STACKED_MIDDLES: usize = 10;

/// The place, counted from the strip over the dock (0), where that strip is lowered into the
/// row of a dock that holds no button. It follows those of `PromptSlots::stacked_middles`.
pub(super) const LOWERED_STRIP: usize = STACKED_MIDDLES + 1;

/// The place where the strip is lowered further, until it stands just above the viewer's hand.
pub(super) const LOWEST_STRIP: usize = LOWERED_STRIP + 1;

/// The place left of a button already in the dock.
pub(super) const BESIDE_DOCK: usize = LOWEST_STRIP + 1;

/// Resolves the slots used by a prompt whose controls can move around the cards.
pub(super) struct PromptSlots<'a> {
    pub(super) bar: Rect,
    pub(super) dock: Rect,
    pub(super) middle: Rect,
    pub(super) clearance: Rect,
    pub(super) asked: Rect,
    pub(super) metrics: FloatingPrompt,
    /// The lowest a control's foot may stand: the window's bottom, inside its safe area.
    pub(super) window_foot: f32,
    /// The least size of text the profile's checks allow, in points, or 0.
    pub(super) text_points: f32,
    /// The least width and height of what a finger presses (`checks.target_points`).
    pub(super) target_points: f32,
    pub(super) scene: Option<&'a PlacementScene>,
    pub(super) held: bool,
    pub(super) opening: bool,
    pub(super) split_gap: Option<super::piles::SplitGap>,
    /// Words the table writes on the shaded table that the pill must stand clear of: the
    /// words for the ends of a pile ordered on the library.
    pub(super) keep_clear: Option<Rect>,
    /// Where the ways to use a card that the prompt offers are drawn over the table (`ways_area`).
    pub(super) ways: Option<Rect>,
    pub(super) phase: (f32, f32),
    /// The phase button in its own slot (`phase::corner`), where the profile gives it one.
    pub(super) phase_corner: Option<Rect>,
    /// The phase icon the bar draws in the middle band, with the view whose phase it shows.
    pub(super) phase_icon: Option<(&'a vellum_protocol::PlayerView, Rect)>,
    pub(super) font_scale: f32,
    pub(super) words: &'a Words,
}

impl<'a> PromptSlots<'a> {
    pub(super) fn new(input: &HudIn<'a>, held: bool) -> Option<Self> {
        let profile = input.profile;
        let metrics = profile.data().hud.floating_prompt?;
        let [bar, dock, middle, clearance, asked, phase] = profile.slots([
            SlotName::PromptBar,
            SlotName::PromptDock,
            SlotName::PromptStacked,
            SlotName::PromptClearance,
            SlotName::PromptAsked,
            SlotName::Phase,
        ]);
        let shared = input.view.is_some_and(|view| view.shared.is_some());
        // The shared piles' column stands at the band's left end, and a pill moved up or down
        // to a height clear of the cards would cover the graveyard or exile pile beside it.
        let bar = clear_of_shared_piles(profile, bar?.rect, shared);
        // A profile that gives the phase icon a slot of its own draws it there instead
        // (`phase::corner`), leaving the whole band to the bar.
        let phase_icon = phase
            .filter(|_| {
                profile.data().hud.table.contains(&Piece::Phase)
                    && profile.slot(SlotName::PhaseIcon).is_none()
            })
            .zip(input.view)
            .map(|(phase, view)| {
                let band = clear_of_shared_piles(profile, phase.rect, shared);
                (view, phase_box(band, shared))
            });
        let phase = phase_icon.map_or((bar.x, bar.x), |(_, bounds)| (bounds.x, bounds.right()));
        let opening = input.view.is_some_and(crate::screens::opening::in_opening)
            && !input
                .prompt
                .is_some_and(crate::screens::opening::asked_on_table);
        let mut dock = dock?.rect;
        if opening
            && let (Some(wrapped), Some(room)) = (
                profile.data().hud.opening.wrapped_hand,
                profile.slot(SlotName::Opening),
            )
        {
            dock.y = room.rect.bottom() - wrapped.dock_bottom - dock.height;
        }
        Some(Self {
            bar,
            dock,
            middle: clear_of_shared_piles(profile, middle?.rect, shared),
            clearance: clearance?.rect,
            asked: asked?.rect,
            metrics,
            window_foot: input.window.size.height - input.window.safe_area.bottom - metrics.gap,
            text_points: profile.data().checks.text_points.unwrap_or(0.0),
            target_points: profile.data().checks.target_points,
            scene: input.placement_scene,
            held,
            opening,
            split_gap: super::piles::split_gap(input, bar, metrics.asked_gap),
            keep_clear: None,
            ways: None,
            phase,
            phase_corner: profile.slot(SlotName::PhaseIcon).map(|slot| slot.rect),
            phase_icon,
            font_scale: input.font_scale,
            words: input.words,
        })
    }

    /// The type size of the line under a prompt's title. Body type is scaled down as far as the
    /// phone's title is from the desktop's, but never under the least text size the phone allows.
    pub(super) fn subtitle_size(&self) -> f32 {
        (type_style::BODY.size * self.metrics.pill_text / type_style::TITLE.size)
            .max(self.text_points)
    }

    /// The phase icon the bar draws in the middle band while the table is not shaded
    /// (`draws_phase`), unless the pill, whose box is `pill`, needed the icon's room.
    pub(super) fn phase_icon(&self, pill: Option<Rect>) -> Option<Element> {
        let (view, bounds) = self.phase_icon.filter(|_| !self.held)?;
        let covered = pill.is_some_and(|pill| {
            pill.x < bounds.right()
                && bounds.x < pill.right()
                && pill.y < bounds.bottom()
                && bounds.y < pill.bottom()
        });
        (!covered).then(|| crate::hud::phase::icon(view, bounds))
    }

    /// Where the middle band's room for a pill or a button starts and ends: beside the phase
    /// icon, which stands at one of the band's ends (`phase_box`), and otherwise at the band's
    /// ends.
    pub(super) fn middle_room(&self) -> (f32, f32) {
        let (phase_left, phase_right) = self.phase;
        let (start, end) = (self.middle.x, self.middle.right());
        if phase_right <= phase_left {
            (start, end)
        } else if phase_left + phase_right > start + end {
            (start, end.min(phase_left - self.metrics.gap))
        } else {
            (start.max(phase_right + self.metrics.gap), end)
        }
    }

    pub(super) fn middle_start(&self) -> f32 {
        self.middle_room().0
    }

    pub(super) fn middle_end(&self) -> f32 {
        self.middle_room().1
    }

    pub(super) fn strip_top(&self) -> f32 {
        self.clearance.bottom()
    }

    /// The foot of the controls stacked over a dock whose foot is at `dock_bottom`, where
    /// `beside_right` is the room a dock standing on the middle band takes at its right end.
    pub(super) fn strip_over(&self, beside_right: f32, dock_bottom: f32) -> f32 {
        let over_dock = dock_bottom - self.dock.height - self.metrics.gap;
        if self.opening {
            over_dock
        } else if beside_right > 0.0 {
            self.strip_top() - self.metrics.gap
        } else {
            over_dock.min(self.strip_top())
        }
    }

    pub(super) fn dock_bottom(&self) -> f32 {
        let bottom = self.dock.bottom();
        if self.opening {
            return bottom;
        }
        self.scene
            .into_iter()
            .flat_map(|scene| scene.group(Group::Hand))
            .map(|card| card.y - self.metrics.gap)
            .fold(bottom, f32::min)
    }

    /// How low the controls over a dock whose foot is at `dock_bottom` may be moved: to just
    /// above the viewer's hand, or to the window's foot while the hand holds no card.
    pub(super) fn lowest_foot(&self, dock_bottom: f32) -> f32 {
        self.scene
            .into_iter()
            .flat_map(|scene| scene.group(Group::Hand))
            .map(|card| card.y - self.metrics.gap)
            .fold(self.window_foot, f32::min)
            .max(dock_bottom)
    }

    pub(super) fn dock(
        &self,
        name: &'static str,
        width: f32,
        narrow: Option<f32>,
        left_middle: Option<Rect>,
    ) -> (Rect, usize) {
        let bottom = self.dock_bottom();
        let height = self.dock.height;
        let strip = rect(self.dock.right() - width, bottom - height, width, height);
        let raised = bottom < self.dock.y + height;
        let middle = |width| {
            raised
                .then(|| self.middle(self.dock.right() - width, width, height))
                .flatten()
        };
        if raised && let Some(scene) = self.scene {
            scene.raise_dock(
                name,
                Rect {
                    y: self.dock.y,
                    ..strip
                },
            );
        }
        let (slot, placed) = self.place(
            name,
            if raised {
                "prompt.dock raised above hand"
            } else {
                "prompt.dock"
            },
            strip,
            [
                middle(width),
                narrow.and_then(middle),
                left_middle.filter(|_| raised),
            ],
        );
        (placed, slot)
    }

    /// A box `width` by `height` on the middle band's line, starting at `left` or as far left
    /// of it as keeps the box within the band's room beside the phase icon, if it fits there.
    /// A control may reach a point or two past the band's top and foot, where the table's card
    /// piles do too (`middle_overhang`), but not past its ends, or into the shared piles' column
    /// at its left. The creatures' rows stand against the band's edges, so a control reaching
    /// further would cover part of a creature that the prompt may let the player pick.
    pub(super) fn middle(&self, left: f32, width: f32, height: f32) -> Option<Rect> {
        let left = left.min(self.middle_end() - width);
        (!self.held
            && height <= self.middle.height + 2.0 * self.metrics.middle_overhang
            && left >= self.middle_start())
        .then(|| {
            rect(
                left,
                self.middle.y + (self.middle.height - height) / 2.0,
                width,
                height,
            )
        })
    }

    /// The places on the middle band's line for stacked controls `width` by `height`, with the
    /// right-hand one starting at `right_at`: each side, centred, then with the box's foot, or
    /// its top, on the band's, which reaches past only one edge of the band and so clears the
    /// creatures' row wherever the cards there leave a gap.
    /// Last, for controls that are only buttons (`buttons_only`) and too wide for every place
    /// before, the same two heights at the right end, narrowed to the room right of the cards
    /// there, then at the left end in the room left of the cards. Buttons wrap their words;
    /// number steps and other controls keep their size.
    pub(super) fn stacked_middles(
        &self,
        right_at: f32,
        width: f32,
        height: f32,
        least: Option<f32>,
    ) -> [Option<Rect>; STACKED_MIDDLES] {
        let start = self.middle_start();
        let narrowed = |up| {
            least.and_then(|least| super::narrow::right_middle(self, (least, width, height), up))
        };
        [
            self.middle(right_at, width, height),
            self.middle(start, width, height),
            self.middle_shifted(right_at, width, height, true),
            self.middle_shifted(right_at, width, height, false),
            self.middle_shifted(start, width, height, true),
            self.middle_shifted(start, width, height, false),
            narrowed(true),
            narrowed(false),
            least.and_then(|least| super::narrow::left_middle(self, (least, width, height), true)),
            least.and_then(|least| super::narrow::left_middle(self, (least, width, height), false)),
        ]
    }

    /// Extend one edge into the play area so a tall stack can use an empty side of a row.
    pub(super) fn middle_shifted(
        &self,
        left: f32,
        width: f32,
        height: f32,
        up: bool,
    ) -> Option<Rect> {
        let left = left.min(self.middle_end() - width);
        let mut top = if up {
            self.middle.bottom() - height
        } else {
            self.middle.y
        };
        // A box that reaches the phase button's column starts below the button.
        if let Some(button) = self.phase_corner
            && left < button.right()
            && button.x < left + width
            && top < button.bottom()
        {
            top = top.max(button.bottom() + self.metrics.gap);
        }
        (!self.held
            && left >= self.middle_start()
            && top >= self.clearance.y
            && top + height <= self.strip_top())
        .then_some(rect(left, top, width, height))
    }

    pub(super) fn place<const N: usize>(
        &self,
        name: &'static str,
        strip_slot: &'static str,
        strip: Rect,
        middle: [Option<Rect>; N],
    ) -> (usize, Rect) {
        let Some(scene) = self.scene else {
            return (0, strip);
        };
        let of = if self.held {
            Vec::new()
        } else {
            let mut of = table_rows();
            of.push(PlacementScene::phase_query());
            of
        };
        let candidates: Vec<_> = std::iter::once(Some(strip))
            .chain(middle)
            .enumerate()
            .filter_map(|(index, bounds)| Some((index, bounds?)))
            .collect();
        // On a crowded board where no place can clear the table, the buttons must still stand
        // somewhere: in the strip, or lowered where that covers less of the cards.
        let boxes = candidates.iter().map(|&(index, bounds)| {
            let slot = if index == 0 {
                strip_slot
            } else if index == BESIDE_DOCK {
                "prompt.stacked (beside dock)"
            } else if index == LOWEST_STRIP {
                "prompt.stacked (lowered onto the hand's edge)"
            } else if index >= LOWERED_STRIP {
                "prompt.stacked (lowered into the empty dock)"
            } else {
                "prompt.stacked (middle band)"
            };
            // The interface check "no overlap" lets a control reach `SLACK` into a card the
            // prompt lets the player pick, so a place that reached further, as the profile's
            // `overlap` allows for other cards, would be chosen and then fail that check.
            (slot, inset(bounds, self.metrics.overlap.min(PICK_SLACK)))
        });
        scene.place_named(name, of, boxes).map_or_else(
            || least_covering(scene, &candidates),
            |(index, _)| candidates[index],
        )
    }
}

/// Of the strip over the dock and the places it is lowered to, the one that covers the least of
/// the table's cards, and the highest of several alike. `candidates` starts with the strip.
fn least_covering(scene: &PlacementScene, candidates: &[(usize, Rect)]) -> (usize, Rect) {
    let covered = |place: Rect| -> f32 {
        [
            Group::YourRows,
            Group::TheirRows,
            Group::Stack,
            Group::Piles,
        ]
        .into_iter()
        .flat_map(|group| scene.group(group))
        .filter_map(|card| intersection(place, card))
        .map(|part| part.width * part.height)
        .sum()
    };
    let mut best = candidates[0];
    let mut least = covered(best.1);
    for &(index, place) in candidates
        .iter()
        .filter(|(index, _)| (LOWERED_STRIP..=LOWEST_STRIP).contains(index))
    {
        let area = covered(place);
        if area < least {
            (best, least) = ((index, place), area);
        }
    }
    best
}

pub(super) fn table_rows() -> Vec<NodeQuery> {
    vec![
        Group::YourRows.children(),
        Group::TheirRows.children(),
        Group::Stack.children(),
        Group::Piles.children(),
        PlacementScene::viewer_controls_query(),
        PlacementScene::viewer_pool_query(),
        PlacementScene::player_counters_query(),
    ]
}
