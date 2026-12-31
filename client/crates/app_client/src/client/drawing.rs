//! `Client::frame`, which builds the frame at a time from the table, the HUD and the flat layer,
//! and the helpers that draw the HUD's parts into it.

use app_screens::screens::Sheet;
use game_hud::hud::banner;
use game_hud::hud::{counts, inspector, notices, piles};
use game_hud::prompts::throw;
use game_play::play::Show;
use game_table::faces::CARD_BACK;
use glam::Vec2;
use kit_base::geometry::plane::ScreenPlane;
use kit_frame::frame::{ElementId, Frame, FrameBuilder, Sound, Wake};
use kit_scene::Tree;
use kit_ui::element::floats;
use kit_ui::input::{FaceSize, Tier};
use kit_ui::layout::{self, Layer};
use vellum_protocol::protocol::Side;

use super::{Client, Screen, features, own, result};

impl Client {
    /// The frame at `now`, in nanoseconds since the client started.
    ///
    /// A part of the frame can read what a later part of the same frame changes: the step row,
    /// the prompt and the revealed cards' pill read the table before the table ends or starts a
    /// script or opens a span, and the inspector, pile counts and hover read what this frame drew
    /// under the pointer. When drawing changed any of those, `settling` says so, and a host that
    /// draws again at the same time, after `prepare`, until it does not, gets a frame that is a
    /// function of `now` and the inputs alone, however often or seldom it drew before
    /// (docs/vellum-3d.md, "Determinism").
    pub fn frame(&mut self, now: u64) -> &Frame {
        self.settle = false;
        if !(self.hold_bug_picture(now) || self.reuse_game_frame(now)) {
            let progress = self.show.script_progress();
            self.draw(now);
            self.settle |= self.show.script_progress() != progress;
        }
        &self.frame
    }

    /// Whether the frame just drawn changed what an earlier part of it read, so that a frame
    /// drawn again at the same time differs (`Client::frame`).
    #[must_use]
    pub fn settling(&self) -> bool {
        self.settle
    }

    /// Draws the frame at `now`, and sets `settle` from what drawing it changed under the
    /// pointer and in the prompt and opening.
    fn draw(&mut self, now: u64) {
        self.now = now;
        let hovered_pile = self.hovered_pile();
        self.features.begin_frame(now);
        // The table plays on its own clock, which the bug report and debug console stop.
        let table_now = self.bug_frame(self.console_frame(now));
        self.prepare_table(table_now);
        let reporting = self.bug_open();
        let console_open = self.console_open();
        self.advance_gesture(now);
        self.close_log_for_inspector();
        self.advance_prompt(table_now);
        self.advance_throw(table_now);
        self.advance_bug_hint(table_now);
        self.settle_pickup();
        let seen_cards = self.seen_cards_mounted();
        self.show.cover_table(self.prompt_cover());
        let targets = self.features.prompts.targets(self.table_open());
        let transitioning =
            self.tick_layer(now) | self.routes.scrolling.moving(now, &self.data().pointer);
        self.show.advance_pointer(table_now);
        self.show.advance_slide(table_now);
        self.inspect_and_view(table_now);
        self.features.update_inspector(inspector::PrepareBackFace {
            layer: &self.layer,
            frame: &self.frame,
        });
        self.pose_opening_coin(table_now);
        self.layer
            .visit_shows(|placement| self.show.update_show(placement));
        let visible = self.hud_shown()
            && !self.features.throw_open()
            && self.show.throw_at(table_now).is_none();
        // An open pile viewer covers the table's life totals and pile counts, not notices.
        let counted = visible && self.features.viewer().open().is_none();
        let card = self.data().card.size();
        let menu_open = self.menu_location().is_some();
        let focus = self.focus_shown().then(|| self.layer.focused()).flatten();
        let named = self.named_by_focus();
        let menu = menu_open.then(|| self.menu_over_no_game());
        let pointer = self.mouse();
        let mut builder = FrameBuilder::new(&mut self.frame, self.tier, card);
        // The flat layer is placed for the table's camera, so the frame takes it even when no
        // game view writes the table, as on the start screen (the "layer drawn" check).
        builder.camera(self.show.table().camera().view_projection);
        self.table_scenes.write(now, &mut builder);
        builder.sounds(refusal(&mut self.features));
        write_table(
            &mut self.show,
            &self.features,
            (table_now, menu),
            &mut builder,
        );
        // The frame may have played its scripts out, which opens the layer (`PromptCover`).
        let covers = self.show.table().prompt_covers();
        // Elements anchored to a card, an ability or a player stand where the table drew it.
        let table = self.show.table();
        table.write_hud_anchors(&mut builder, visible);
        self.layer
            .follow(|subject| game_hud::hud::anchors::spot_of(&builder, subject));
        self.features
            .inspector()
            .place_back_face(&mut self.layer, &builder, table.profile());
        update_hud_features(
            &mut self.features,
            &mut self.layer,
            (&self.show, &builder),
            (table_now, self.tier),
            (visible, counted, covers, hovered_pile),
            targets,
            &self.words,
        );
        Tree::solve_float_anchors(&mut self.layer, &builder);
        let (layout_nodes, text_runs) = self.layer.take_work();
        builder.layout_work(layout_nodes, text_runs);
        builder.reconciliation_work(self.layer.take_reconciled());
        builder.placement_work(table.take_placed(), self.show.take_compiled());
        builder.focus_work(self.features.navigation.take_probes());
        // The bug report is drawn whether or not the table has settled (`bug`). Hold back prompts
        // that wait for the table until `viewing_frame` has rebuilt the opening screen for any
        // script that just finished playing, so Keep cannot be pressed before the opening
        // places the hand's cards in its boxes.
        let settled = self.show.settled() && !self.features.opening.view_pending(&self.show);
        self.features.layer_open = reporting || console_open || settled || seen_cards;
        own::focus_catalog_prompt(&mut self.features, &mut self.layer, settled);
        let plane = table.camera().screen_plane();
        let open = layer_open(&self.features, reporting, console_open);
        let throwing = write_game_layer(
            &self.show,
            &self.features,
            &self.layer,
            &plane,
            (table_now, self.settings.font_scale.factor(), named),
            (visible, open, menu != Some(true)),
            &mut builder,
        );
        self.show.write_scroll((table_now, visible), &mut builder);
        let lit = (menu_open, focus, pointer);
        (self.features).draw_menu(lit, now, reporting, &plane, &mut builder);
        builder.finish();
        if self.features.game_log_open() {
            game_hud::hud::log::mark_covered_cards(&mut self.frame);
        }
        self.follow_entry();
        self.finish_frame(now, table_now, transitioning || throwing);
        self.update_navigation(transitioning);
        self.place_story();
    }

    /// Whether a menu open now draws over the empty table. The menu draws over a game in
    /// progress, which the player can go back to, and over the empty table otherwise: a game
    /// that has ended is gone once the player leaves its result for the menu.
    fn menu_over_no_game(&self) -> bool {
        self.features.screen != Screen::Game && !self.game_in_progress()
    }

    /// Runs the soft-lock runtime probe on the finished frame and shows the console hint when
    /// a human decision has had nothing clickable for five seconds.
    fn check_soft_lock(&mut self, now: u64) -> bool {
        if self.features.screen != Screen::Game
            || self.features.sheet.is_some()
            || self.console_open()
            || self.bug_open()
            || !self.settled()
            || self.features.opening.view_pending(&self.show)
            || self.waiting_for_reply()
        {
            self.features.console_mut().soft_lock.pause();
            return false;
        }
        // An answered click closes the prompt before the next game view arrives.
        let open = self.features.prompts.decision();
        if self
            .features
            .console_mut()
            .soft_lock
            .check(now, open, &self.frame)
        {
            self.show_failure(super::Failure::SoftLocked);
            return true;
        }
        false
    }

    /// On the phone, an inspected card and the log sheet cannot cover one another.
    /// Updates the card inspector and the viewing/revealed HUD, re-running the inspector if the
    /// Revealed Cards pill moved in this frame.
    fn inspect_and_view(&mut self, table_now: u64) {
        self.inspect(table_now);
        let revealed_before = self.layer.float_rect(kit_ui::element::floats::REVEALED);
        self.viewing_frame(table_now);
        if self.layer.float_rect(kit_ui::element::floats::REVEALED) != revealed_before {
            self.inspect(table_now);
        }
    }

    fn close_log_for_inspector(&mut self) {
        if self.features.inspector().pinned()
            && self.features.game_log_open()
            && self.show.table().profile().size_class()
                == kit_base::data::profiles::SizeClass::Compact
        {
            self.dispatch(&kit_ui::element::Action::new(
                game_hud::hud::log::Message::Close,
            ));
        }
    }

    /// Updates hover over the drawn frame and schedules its successor.
    fn finish_frame(&mut self, now: u64, table_now: u64, transitioning: bool) {
        let soft_locked = self.check_soft_lock(now);
        // This frame may have played the game's last script out, which starts the result music.
        self.refresh_music();
        self.features.prompts.placed_let_go(&mut self.show);
        let hover_pose_changed = self.point_hover(table_now);
        // The inspector and a pile's count follow what was just found under the pointer in the
        // next frame, and a prompt whose view has just played out draws its marks in it.
        let own_due = self.features.prompts.due() && self.show.settled();
        let inspecting = self.features.inspector().needs_frame(self.hovered_slot());
        // Drawing the table can settle the last script after the result banner
        // was checked. Start it on the next frame even when the table is still.
        let screen_pending = self.features.opening.view_pending(&self.show)
            || self.features.result_intro.pending(&self.show);
        let piles_due = self
            .features
            .piles()
            .due(self.show.pointer().hovered_pile());
        self.settle = hover_pose_changed || own_due || screen_pending || inspecting || piles_due;
        // The console pauses the table, but a report beneath it can still finish its capture.
        self.wake = if self.console_open() && !transitioning {
            self.bug_wake(table_now)
        } else if soft_locked
            || transitioning
            || hover_pose_changed
            || self.seen_cards_need_layout(table_now)
            || own_due
            || screen_pending
            || inspecting
            || piles_due
        {
            Wake::Now
        } else {
            self.timed_wake(table_now)
                .or_at(self.features.console().soft_lock.due())
        };
    }
}

/// Paints the screen and its live decorations. A held or tumbling card needs another frame.
fn write_game_layer(
    show: &Show,
    features: &features::Features,
    layer: &Layer,
    plane: &ScreenPlane,
    (table_now, font_scale, named): (u64, f32, Option<Side>),
    (visible, open, result_visible): (bool, bool, bool),
    builder: &mut FrameBuilder,
) -> bool {
    let table = show.table();
    let faces = show.faces();
    // While scripts play only what waits for the table (`Element::waits`) is left out.
    let face_layers = |face, size| match size {
        FaceSize::Board => faces.board_layer_of(face),
        FaceSize::Full => faces.full_layer_of(face),
    };
    let layers = layout::FaceLayers {
        back: CARD_BACK,
        layer: &face_layers,
    };
    let mut throwing = false;
    layer.write_with(builder, plane, open, Some(&layers), |builder| {
        draw_orb_effects(show, features, (table_now, visible), builder);
        if result_visible {
            result::write(show, features, table_now, plane, builder);
        }
        if open
            && features.throw_open()
            && features.screen == Screen::Game
            && features.sheet.is_none()
        {
            throwing = features.throw_state().draw(
                table_now,
                (table.profile(), font_scale),
                table.data().pointer.throw,
                faces,
                plane,
                builder,
            );
        }
        if let Some(thrown) = show.throw_at(table_now) {
            let view = show.shown().map(|update| &update.view);
            throw::draw_watched(thrown, view, table, faces, plane, builder);
        }
        if visible {
            game_hud::hud::orb_marks::write(
                show.lit(),
                show.focused_player().or(named),
                table_now,
                table,
                plane,
                layer.icons(),
                builder,
            );
        }
    });
    throwing
}

/// Draws the life orbs' turn and decision glows, the AI thinking indicator and the pulse in the
/// chevrons of the players' speeds.
fn draw_orb_effects(
    show: &Show,
    features: &features::Features,
    (now, orbs): (u64, bool),
    builder: &mut FrameBuilder<'_>,
) {
    let table = show.table();
    let plane = table.camera().screen_plane();
    features.avatar_glows().write(
        &game_hud::hud::avatar_glow::Draws {
            table,
            plane: &plane,
            view: show.shown().map(|update| &update.view),
            latest: show.latest().map(|update| &update.view),
            now,
            shown: orbs && !features.opening.shown,
            defeated: defeated(show, features, now),
        },
        builder,
    );
    features
        .banner_state()
        .draw_thinking(table, &plane, now, builder);
    if orbs {
        game_hud::hud::badges::write_pulse(table, &plane, features.shown_speeds, now, builder);
    }
}

/// How dark each seat's orb has gone for losing the game.
fn defeated(show: &Show, features: &features::Features, now: u64) -> [f32; 2] {
    features.avatar_glows().defeat_levels(
        (
            show.shown().map(|update| &update.view),
            show.latest().map(|update| &update.view),
        ),
        show.lit(),
        now,
        &show.table().data().hud.avatar_glow,
    )
}

/// Updates the HUD features (totals, piles, notices, rows and banner) for the current frame.
fn update_hud_features(
    features: &mut features::Features,
    layer: &mut Layer,
    (show, builder): (&Show, &FrameBuilder<'_>),
    (table_now, tier): (u64, Tier),
    (visible, counted, covers, hovered_pile): (bool, bool, bool, Option<usize>),
    targets: [bool; kit_ui::element::floats::SIDES],
    words: &game_table::words::Words,
) {
    let table = show.table();
    // Each total shows what `prepare` laid out, over the opening too, as the web's does.
    let opening = features.opening.shown;
    let defeated = defeated(show, features, table_now);
    let inspector = layer.float_rect(floats::INSPECTOR);
    let readouts = [floats::POOL, floats::PLAYER_COUNTERS];
    let previous_readouts =
        inspector.map(|_| readouts.map(|group| group.map(|id| layer.float_rect(id))));
    features.totals(counts::Draw {
        layer,
        counts: show.counts(),
        latest: show.latest().map(|update| &update.view),
        effects: show.effects(),
        now: table_now,
        table,
        tier,
        visible: counted,
        targets,
        dimmed: opening,
        defeated,
        words,
    });
    // A chooser's shade can fall over the table in the frame whose inspector still read the
    // card the frame before found under the pointer: its float would lie over the chooser.
    let shaded = !features.inspector().pinned()
        && features
            .inspector()
            .shown()
            .is_some_and(|shown| !table.hoverable(usize::from(shown.slot.0)));
    if shaded {
        layer.float(floats::INSPECTOR, None);
        features.inspect(&game_hud::hud::inspector::Message::Invalidate);
    }
    // A readout can return with the table after the inspector chose its position from the last
    // frame. If it would cover the inspector, wait for the next frame, when placement can see both.
    if let Some((inspector, previous_readouts)) = inspector.zip(previous_readouts)
        && readouts
            .into_iter()
            .flatten()
            .zip(previous_readouts.into_iter().flatten())
            .any(|(id, previous)| {
                layer
                    .float_rect_now(id, |anchor| builder.anchor_bounds(anchor))
                    .is_some_and(|rect| {
                        Some(rect) != previous
                            && kit_scene::hit::intersection(rect, inspector).is_some()
                    })
            })
    {
        layer.float(floats::INSPECTOR, None);
        features.inspect(&game_hud::hud::inspector::Message::Invalidate);
    }
    features.update_piles(piles::Draw {
        layer,
        table,
        hovered: hovered_pile,
        visible: counted && !covers && !features.game_log_open(),
        stack_count: show.counts().stack,
        stack_items: show.counts().stack_items,
        words: show.words(),
    });
    // Notices stand clear of floats written above: a rising life gain, and the inspector or
    // back face the turn banner stands down for. Those follow an anchor, so they need this
    // frame's anchor pass, or the banner is drawn across one on the frame it appears.
    if !show.notices().is_empty() {
        Tree::solve_float_anchors(layer, builder);
    }
    features.notices(notices::Draw {
        layer,
        notices: show.notices(),
        now: table_now,
        table,
        builder,
        visible: visible && !opening,
    });
    // Solve the HUD floats' anchors before sampling the step banner so that `Banner::write`
    // sees the opponent's life-change popup at its current-frame box rather than None or a
    // previous frame's position.
    Tree::solve_float_anchors(layer, builder);
    features.banner(banner::Draw {
        layer,
        view: show.shown().map(|update| &update.view),
        latest: show.latest().map(|update| &update.view),
        now: table_now,
        visible,
        orb_scale: table.layout().play.life.orb_scale,
        tuning: table.data().hud,
        hangs_from: table.combat_banner_point(),
        show_step: !table
            .profile()
            .data()
            .is_compact_by_size(table.camera().window.size),
        middle: (table.camera().window.size.width, table.middle()),
        reduced_motion: builder.reduced_motion(),
    });
}

/// The refusal sound, when an input was refused since the last frame.
fn refusal(features: &mut features::Features) -> Option<Sound> {
    std::mem::take(&mut features.refused).then(|| Sound {
        id: game_play::sound::id("no"),
        theirs: false,
    })
}

/// The table under an open menu when no game is drawn: before a game view arrives, or after a
/// game has ended. Its ambient light turns the
/// clockwork, and like the menu's own motion it stops while the window is unfocused or hidden.
fn write_menu_table(
    show: &Show,
    features: &features::Features,
    no_game_drawn: bool,
    now: u64,
    builder: &mut FrameBuilder<'_>,
) {
    if !no_game_drawn {
        return;
    }
    let background = &features.background;
    if background.unfocused || background.suspended {
        show.table().write_floor(builder);
    } else {
        show.table().write_empty(now, builder);
    }
}

impl features::Features {
    /// Moves the lit faces: the card of the open menu location (`card`, from
    /// `Client::menu_location`), or else the HUD buttons over the table, which the Enhanced tier
    /// records as bare faces. Either stops while the window is unfocused or hidden, and a
    /// Baseline table, with no face, is left still.
    fn draw_menu(
        &mut self,
        (card, focus, pointer): (bool, Option<ElementId>, Option<Vec2>),
        now: u64,
        reporting: bool,
        plane: &ScreenPlane,
        builder: &mut FrameBuilder<'_>,
    ) {
        let background = !self.background.unfocused && !self.background.suspended;
        if let Some(menu) = &mut self.menu {
            if card && background {
                menu.motion.write(
                    now,
                    self.sheet.is_none()
                        && !reporting
                        && self.screen == Screen::Start
                        && menu.page == app_screens::screens::start::menu::Page::Home,
                    menu.pointer,
                    focus,
                    plane,
                    builder,
                );
            } else {
                menu.motion.pause();
            }
        }
        if !card
            && background
            && self.screen == Screen::Game
            && !builder.menu_faces_mut().is_empty()
        {
            self.table_motion
                .write(now, false, pointer, focus, plane, builder);
        } else {
            self.table_motion.pause();
        }
    }
}

/// Writes the table at `now`, with the hands unless the analytics sheet is open. `menu` says
/// whether a menu is open, and if so whether it draws over no game
/// (`Client::menu_over_no_game`). Under an open menu with no game shown, or over no game, it
/// writes the menu's empty table instead of the game.
fn write_table(
    show: &mut Show,
    features: &features::Features,
    (now, menu): (u64, Option<bool>),
    builder: &mut FrameBuilder<'_>,
) {
    let show_hands = features.sheet != Some(Sheet::Analytics);
    show.set_sheet_open(features.sheet.is_some());
    let bare = menu == Some(true);
    if !bare || show.shown().is_none() {
        show.frame_with_hands(now, show_hands, builder);
    }
    write_menu_table(
        show,
        features,
        bare || (menu.is_some() && show.shown().is_none()),
        now,
        builder,
    );
}

/// The bug report and debug console freeze the screen. Keep hidden prompts hidden until play resumes.
fn layer_open(features: &features::Features, reporting: bool, console_open: bool) -> bool {
    if reporting {
        features.bug().screen_open
    } else if console_open {
        features.console().screen_open
    } else {
        features.layer_open
    }
}
