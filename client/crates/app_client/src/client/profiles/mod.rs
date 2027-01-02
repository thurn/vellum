//! Profile-specific projections of the resting table for screen placement.

use app_screens::screens::Screen;
use game_hud::art::orb;
use game_hud::hud::phase::{middle_band, phase_box};
use game_hud::hud::placement_scene::{Group, PlacementScene};
use game_hud::prompts::Piles;
use game_table::table::labels::ABILITY_ROLE;
use game_table::table::{Camera, Objects, PILE_IDS, PILE_SLOTS, PileShown, Place};
use kit_base::data::profiles::{Piece, SlotName};
use kit_base::geometry::Rect;
use kit_frame::frame::{ElementId, Role, ability_element};
use kit_scene::hit::corner_bounds;
use kit_ui::element::floats;
use vellum_protocol::PlayerView;
use vellum_protocol::protocol::{Side, ZoneName};

const SHOWN_BOARD_IDS: u32 = 1 << 31;

impl super::Client {
    /// Projects resting objects for compact control placement. Manual controls clear
    /// the cards still showing during the transition as well as the arriving view.
    pub(super) fn placement_scene(&self) -> Option<PlacementScene> {
        let profile = self.show.table().profile();
        let reveal_pick = self
            .features
            .prompts
            .answerable_prompt()
            .and_then(Piles::of)
            .is_some_and(Piles::is_reveal_pick);
        if profile.data().hud.floating_prompt.is_none() && !reveal_pick {
            return None;
        }
        let mut layout = PlacementScene::default();
        if self.probe.is_some() {
            layout.record();
        }
        let Some(update) = self.show.latest() else {
            return Some(layout);
        };
        let table = self.show.table();
        let camera = table.camera();
        // A prompt is laid out before its script plays. A card may land in a pile
        // during playback while the same prompt stays open.
        let latest = self.show.latest_objects();
        for index in 0..PILE_SLOTS {
            let (side, zone) = PileShown::of_index(index);
            let id = PILE_IDS + u32::try_from(index).expect("a few dozen pile slots");
            let coming = table
                .pile_in(latest, side, zone)
                .map(|(_, corners)| corners);
            let shown = table.pile(side, zone).map(|(_, corners)| corners);
            if let Some(corners) = coming {
                layout.register_pile(ElementId(id), corners);
            }
            if let Some(corners) = shown.filter(|corners| Some(*corners) != coming) {
                layout.register_pile(ElementId(SHOWN_BOARD_IDS + id), corners);
            }
        }
        let life = table.life_centre(Side::YOU);
        let scale = table.layout().play.life.orb_scale;
        let half_width = orb::ART[2] * scale / 2.0;
        let half_height = orb::ART[3] * scale / 2.0;
        let left = half_width;
        layout.register_viewer_controls(Rect {
            x: life.x - left,
            y: life.y - half_height,
            width: half_width + left,
            height: 2.0 * half_height,
        });
        // The viewer's floating mana pool stands beside the orb while mana is unspent. Its box
        // is the one the layer measured in the last frame, so a pool that has just appeared is
        // kept clear of from the next frame on.
        if let Some(pool) = self.layer.float_rect(floats::POOL[Side::YOU.index()]) {
            layout.register_viewer_pool(pool);
        }
        self.register_player_counters(&mut layout, &update.view);
        let tray = self
            .features
            .prompts
            .answerable_prompt()
            .and_then(Piles::of);
        project(&mut layout, &update.view, latest, camera, 0, tray);
        if self.features.screen == Screen::Game {
            let scale = table.layout().play.life.orb_scale;
            let width = orb::ART[2] * scale;
            let height = orb::ART[3] * scale;
            let life = table.life_centre(Side::YOU);
            layout.register_viewer_orb(Rect {
                x: life.x - width / 2.0,
                y: life.y - height / 2.0,
                width,
                height,
            });
            let opponent = table.life_centre(Side::OPPONENT);
            layout.register_opponent_orb(Rect {
                x: opponent.x - width / 2.0,
                y: opponent.y - height / 2.0,
                width,
                height,
            });
        }
        // The phase icon stands in the middle band, or in a slot of its own on a profile that
        // gives it one (the phone's corner button). Either way the prompt's controls keep clear.
        if self.features.screen == Screen::Game && profile.data().hud.table.contains(&Piece::Phase)
        {
            if let Some(slot) = profile.slot(SlotName::PhaseIcon) {
                layout.phase(slot.rect);
            } else if let Some(band) = middle_band(profile, &update.view) {
                layout.phase(phase_box(band, update.view.shared.is_some()));
            }
        }
        Some(layout)
    }

    /// Registers the row of counter badges (such as energy) beside each player's life total,
    /// where the layer measured it in the last frame. A row that has just appeared was not
    /// measured, so its size is estimated from how many kinds of counter the player has.
    fn register_player_counters(&self, layout: &mut PlacementScene, view: &PlayerView) {
        let table = self.show.table();
        let font_scale = self.settings.font_scale.factor();
        for (side, state) in view.players.sides() {
            let counters = self
                .layer
                .float_rect(floats::PLAYER_COUNTERS[side.index()])
                .or_else(|| {
                    let count = state.named_counters.iter().filter(|c| c.count != 0).count();
                    if count == 0 {
                        return None;
                    }
                    let centre = table.life_centre(side) + table.counter_offset(side);
                    let height = (kit_base::tokens::type_style::ENERGY_SYMBOL.size * font_scale
                        + 4.0)
                        .max(kit_base::tokens::size::PLAYER_COUNTER_WIDTH);
                    let width = (kit_base::tokens::size::PLAYER_COUNTER_WIDTH * 2.5 * font_scale)
                        * count as f32;
                    Some(Rect {
                        x: centre.x - kit_base::tokens::size::PLAYER_COUNTER_WIDTH / 2.0,
                        y: centre.y - height / 2.0,
                        width,
                        height,
                    })
                });
            if let Some(counters) = counters {
                layout.register_player_counters(side, counters);
            }
        }
    }

    /// The right edge of the viewer's player counter badges beside their step stops, in window
    /// points, so the desktop prompt dock wraps before reaching them.
    pub(super) fn your_counters_right(&self) -> Option<f32> {
        let side = Side::YOU;
        self.layer
            .float_rect(floats::PLAYER_COUNTERS[side.index()])
            .or_else(|| {
                let view = &self.show.latest()?.view;
                let state = view.players.at(side);
                let count = state.named_counters.iter().filter(|c| c.count != 0).count();
                if count == 0 {
                    return None;
                }
                let table = self.show.table();
                let font_scale = self.settings.font_scale.factor();
                let centre = table.life_centre(side) + table.counter_offset(side);
                let height = (kit_base::tokens::type_style::ENERGY_SYMBOL.size * font_scale + 4.0)
                    .max(kit_base::tokens::size::PLAYER_COUNTER_WIDTH);
                let width = (kit_base::tokens::size::PLAYER_COUNTER_WIDTH * 2.5 * font_scale)
                    * count as f32;
                Some(Rect {
                    x: centre.x - kit_base::tokens::size::PLAYER_COUNTER_WIDTH / 2.0,
                    y: centre.y - height / 2.0,
                    width,
                    height,
                })
            })
            .map(Rect::right)
    }

    /// The right edge of the permanents in the back row at the bottom of the table, where the
    /// profile writes a prompt's question in the desktop's dock. The dock's title is written right
    /// of it. On a table of more than two players the row beside the dock is another player's.
    pub(super) fn back_row_right(&self) -> Option<f32> {
        let table = self.show.table();
        self.features.prompts.answerable_prompt()?;
        if table.profile().data().hud.floating_prompt.is_some() {
            return None;
        }
        let view = &self.show.latest()?.view;
        let (objects, camera) = (self.show.latest_objects(), table.camera());
        let (row_top, _) = game_hud::prompts::bar::back_row_with(table.profile(), camera);
        view.objects
            .iter()
            .filter(|object| object.zone == ZoneName::Battlefield)
            .filter_map(|object| objects.card_pose(usize::from(object.slot.0)))
            .map(|pose| corner_bounds(camera.card_corners(pose.transform())))
            // The creatures stand above the row, with what is attached to them.
            .filter(|card| card.bottom() > row_top)
            .map(Rect::right)
            .reduce(f32::max)
    }
}

/// Adds each board's projected resting objects. The last displayed board uses a separate id
/// range so both positions can coexist when the same card moves between zones.
fn project(
    layout: &mut PlacementScene,
    view: &PlayerView,
    objects: &Objects,
    camera: &Camera,
    id_offset: u32,
    tray: Option<Piles<'_>>,
) {
    for object in &view.objects {
        let group = match object.zone {
            ZoneName::Battlefield if object.table_side() == Side::YOU => Group::YourRows,
            ZoneName::Battlefield => Group::TheirRows,
            ZoneName::Stack => Group::Stack,
            ZoneName::Hand if object.owner == Side::YOU => Group::Hand,
            // Only the viewer's own hand row bounds the dock. The opponent's playable graveyard
            // cards lie in the opponent's hand row at the top of the table.
            _ if game_table::table::in_hand_fan(object)
                && game_table::table::Group::of_in(object, view.shared.is_some())
                    == Some(game_table::table::Group::Hand(Side::YOU)) =>
            {
                Group::Hand
            }
            // What an opponent may cast from outside their hand, such as their commander.
            ZoneName::Command | ZoneName::Exile
                if object.owner != Side::YOU && game_table::table::in_hand_fan(object) =>
            {
                Group::TheirFans
            }
            // A visible card in an opponent's hand.
            ZoneName::Hand if object.owner != Side::YOU => Group::TheirFans,
            // Exile cards shown beside the permanent that holds them are interactive, too.
            ZoneName::Exile => match objects.card_place(usize::from(object.slot.0)) {
                Some(Place::Card {
                    side: Side::YOU,
                    row: Some(_),
                    ..
                }) => Group::YourRows,
                Some(Place::Card { row: Some(_), .. }) => Group::TheirRows,
                _ => continue,
            },
            _ => continue,
        };
        // A raised card keeps its zone in the view, but its tray pose is not a hand or row
        // obstacle. In particular, treating a tray card as part of the hand raises the dock
        // above the tray, where it can cover the browser toggle or leave the safe area.
        if tray.is_some_and(|piles| piles.contains(object.slot)) {
            continue;
        }
        if let Some(pose) = objects.card_pose(usize::from(object.slot.0)) {
            layout.object(
                ElementId(id_offset + u32::from(object.slot.0)),
                Role::Card,
                group,
                pose,
                camera.card_box(&pose).0,
            );
        }
    }
    for (id, pose) in objects.ability_poses() {
        layout.object(
            ElementId(id_offset + ability_element(id).0),
            ABILITY_ROLE,
            Group::Stack,
            pose,
            camera.card_box(&pose).0,
        );
    }
}
