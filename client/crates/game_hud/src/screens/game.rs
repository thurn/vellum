//! The game screen: the flat layer over the table while a game goes on, from its opening hand
//! to its end. Each piece of it is built in a file of its own (`hud`, `inspect`, `prompts`
//! and this module's `opening` and `game_over`), and this function puts them together. The
//! inspector and the Revealed Cards pill are not among them: the client shows each as a float
//! (`inspect::inspector`, `inspect::revealed`).

use glam::Vec2;

use super::opening;
use crate::hud::{HudIn, phase};
use crate::prompts;
use kit_base::data::profiles::Piece;
use kit_base::tokens::{color, space, type_style};
use kit_ui::element::{Action, Anchor, Element, holder, row, text};
use vellum_messages::Msg;
use vellum_protocol::match_play::MatchPhase;
use vellum_protocol::protocol::Status;

/// The source of the game screen composition, for the client map.
pub const SOURCE: &str = file!();

/// The registered views the active profile places on the game screen.
#[derive(Default)]
pub struct Furniture {
    pub prompt: Option<Element>,
    pub players: Option<Element>,
    pub companions: Option<Element>,
    /// The phone's buttons to an exile pile whose graveyard is empty (`hud::exile`).
    pub exile: Option<Element>,
    pub companion_dialog: Option<Element>,
    /// The badges of the monarch and other designations with rules of their own.
    pub badges: Option<Element>,
    pub steps: Option<Element>,
    pub dock_full_control: Option<Element>,
    pub band_full_control: Option<Element>,
    pub viewer: Option<Element>,
    /// A tools build's debug control at the table's top edge, such as the playground's dock,
    /// which places itself.
    pub tools: Option<Element>,
}

/// Composes the HUD in the order its profile gives. The opening dims the
/// furniture underneath it. The prompt and its controls remain above the scrim.
#[must_use]
pub fn game(
    input: &HudIn,
    mut views: Furniture,
    log: Option<Element>,
    result: Option<Element>,
    menu: Action,
) -> Element {
    let layout = &input.profile.data().hud;
    let opening = opening::opening(input);
    let is_opening = opening.is_some();
    let viewing = views.viewer.is_some();
    // The opening screen's Play and Draw buttons are as unreachable under a pile viewer as a
    // prompt's: the viewer's cards cover them, so a press at the buttons' centre reaches a card.
    let opening = opening.filter(|_| !viewing);
    // A pile viewer is modal: a press cannot reach the prompt beneath it, so it is left out
    // with the rest of the furniture, as Arena fades its pass button under its card browser.
    let prompt = views
        .prompt
        .filter(|_| !opening::choosing_start(input) && !viewing);
    let shade = prompt.as_ref().and_then(|_| prompts::question_shade(input));
    let covers = !input.browser_hidden && input.prompt.is_some_and(prompts::covers_table);
    let log_sheet_open = log.is_some() && layout.overlays.contains(&Piece::LogSheet);
    let overlays = overlays(input, log, result, views.viewer);
    let mut menu = Some(menu);
    let mut game = holder().name("game");

    let under_prompt = (!is_opening && !viewing && covers && layout.table.contains(&Piece::Phase))
        .then(|| middle(input, views.band_full_control.take(), true))
        .flatten();
    let mut furniture = Vec::with_capacity(layout.table.len());
    let mut phase_drawer = None;
    if !is_opening && !viewing && input.sheet.is_none() {
        furniture.extend(match_indicator(input));
    }

    if !viewing && (!is_opening || layout.table_under_opening) {
        for &piece in &layout.table {
            let element = match piece {
                Piece::Players => views.players.take(),
                Piece::StepStops => views.steps.take(),
                Piece::FullControl if !is_opening => views.dock_full_control.take(),
                Piece::Phase if !covers => middle(
                    input,
                    views.band_full_control.take(),
                    prompt.is_none() || !prompts::bar::draws_phase(input),
                ),
                Piece::Menu if input.sheet.is_none() && input.view.is_some() => menu
                    .take()
                    .and_then(|press| phase::menu(input.profile, input.words, press)),
                _ => None,
            };
            furniture.extend(element);
        }
        // A profile with `phase::corner` shows stops via this button in `log_area`; hide it while
        // the log sheet occupies `log_area`.
        if layout.table.contains(&Piece::Phase) && !is_opening && !log_sheet_open {
            let panel = views.steps.take();
            if let Some(button) = input
                .view
                .and_then(|view| phase::corner(view, input.profile, panel.is_some()))
            {
                if let Some(panel) = panel {
                    let mut drawer = holder()
                        .name("phase drawer")
                        .modal()
                        .child(panel)
                        .child(button);
                    drawer.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
                    phase_drawer = Some(drawer);
                } else {
                    furniture.push(button);
                }
            }
        }
    }
    if !is_opening
        && shade.is_none()
        && furniture.is_empty()
        && overlays.is_empty()
        && views.companions.is_none()
        && views.exile.is_none()
        && views.badges.is_none()
        && views.tools.is_none()
        && !layout.anchored_to_window
    {
        return prompt.unwrap_or_else(|| row().name("game"));
    }
    if is_opening && layout.table_under_opening {
        game.children.extend(furniture);
        game.children.extend(opening);
        game.children.extend(prompt);
    } else {
        game.children.extend(opening);
        game.children.extend(under_prompt);
        game.children.extend(prompt);
        game.children.extend(furniture);
    }
    game.children.extend(shade);
    if !viewing {
        game.children.extend(views.badges.take());
        game.children.extend(views.companions.take());
        game.children
            .extend(views.exile.take().filter(|_| !is_opening));
        game.children.extend(views.companion_dialog.take());
    }
    game.children.extend(views.tools.take());
    game.children.extend(phase_drawer);
    game.children.extend(overlays);
    if layout.anchored_to_window {
        game.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
    }
    game
}

fn match_indicator(input: &HudIn) -> Option<Element> {
    let view = input.view?;
    let game = view.match_view.as_ref()?;
    if game.phase != MatchPhase::Playing
        || matches!(
            view.status,
            Status::Idle | Status::Stopped | Status::Over { .. }
        )
    {
        return None;
    }
    let area = input.profile.window().safe_rect();
    let label = input.words.format(&Msg::hud_opening_match_score(
        game.game_number.to_string(),
        game.wins.you.to_string(),
        game.wins.opponent.to_string(),
    ));
    let mut score = text(&label)
        .style(type_style::PILL)
        .color(color::TEXT)
        .background(color::PANEL)
        .padding(space::S)
        .passes(true);
    score.anchor = Some(Anchor::Point(
        Vec2::new(area.x + space::S, area.y + space::S),
        Vec2::ZERO,
    ));
    Some(score)
}

fn middle(input: &HudIn, full_control: Option<Element>, with_phase: bool) -> Option<Element> {
    phase::middle(input.view?, full_control, input.profile, with_phase)
}

fn overlays(
    input: &HudIn,
    mut log: Option<Element>,
    mut result: Option<Element>,
    mut viewer: Option<Element>,
) -> Vec<Element> {
    let viewing = viewer.is_some();
    input
        .profile
        .data()
        .hud
        .overlays
        .iter()
        .filter_map(|piece| match piece {
            Piece::LogColumn | Piece::LogSheet if !viewing && input.sheet.is_none() => log.take(),
            Piece::Viewer => viewer.take(),
            // The result blurs everything drawn before it, including floats.
            Piece::Result => result.take().map(Element::waits),
            _ => None,
        })
        .collect()
}
