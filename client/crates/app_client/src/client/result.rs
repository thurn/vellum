//! The flare and rings behind the game's result.

use super::Show;
use super::features;
use game_hud::screens::game_over::fx;
use kit_frame::frame::FrameBuilder;
use vellum_protocol::match_play::MatchPhase;
use vellum_protocol::protocol::{OutcomeView, PlayerView, Status};

/// The result between games holds the sideboard editor until the banner is finished.
#[derive(Default)]
pub(super) enum Intro {
    #[default]
    Before,
    Showing {
        until: u64,
    },
    Finished,
}

impl Intro {
    // A rejoined seat can mount the result before the first settled frame
    // starts its banner. Keep the editor out of that frame too.
    pub(super) fn holds_editor(&self, view: Option<&PlayerView>) -> bool {
        match self {
            Self::Before => fx::tint_of(view.and_then(view_outcome)).is_some(),
            Self::Showing { .. } => true,
            Self::Finished => false,
        }
    }

    pub(super) fn pending(&self, show: &Show) -> bool {
        matches!(self, Self::Before) && sideboarding(show) && fx::tint_of(outcome(show)).is_some()
    }

    pub(super) fn due(&self) -> Option<u64> {
        match self {
            Self::Showing { until } => Some(*until),
            Self::Before | Self::Finished => None,
        }
    }
}

fn outcome(show: &Show) -> Option<&OutcomeView> {
    view_outcome(&show.shown().filter(|_| show.settled())?.view)
}

fn view_outcome(view: &PlayerView) -> Option<&OutcomeView> {
    let Status::Over { outcome } = &view.status else {
        return None;
    };
    Some(
        view.match_view
            .as_ref()
            .filter(|game| game.phase != MatchPhase::Playing)
            .and_then(|game| game.last_result.as_ref())
            .unwrap_or(outcome),
    )
}

pub(super) fn advance(show: &Show, features: &mut features::Features, now: u64) -> bool {
    match features.result_intro {
        Intro::Before if features.result_intro.pending(show) => {
            features.result_intro = Intro::Showing {
                until: now + fx::DURATION,
            };
        }
        Intro::Showing { until } if now >= until || !sideboarding(show) => {
            features.result_intro = Intro::Finished;
        }
        _ => return false,
    }
    true
}

fn sideboarding(show: &Show) -> bool {
    show.shown()
        .and_then(|update| update.view.match_view.as_ref())
        .is_some_and(|game| game.phase == MatchPhase::Sideboarding)
}

/// Writes the flare and rings behind the game's result, when the table shows a game that has
/// ended and its result is not put aside.
pub(super) fn write(
    show: &Show,
    features: &features::Features,
    now: u64,
    plane: &kit_base::geometry::plane::ScreenPlane,
    builder: &mut FrameBuilder<'_>,
) {
    use kit_base::data::profiles::SlotName;
    let profile = show.table().profile();
    // The result screen waits for the game-ending script, including the loser's dwell. Its
    // flare must wait with it, so that it neither covers the burst nor finishes before the title.
    let outcome = (!sideboarding(show) || features.result_intro.due().is_some())
        .then(|| outcome(show))
        .flatten();
    let Some(area) = profile.slot(SlotName::Result).map(|slot| slot.rect) else {
        return;
    };
    features.result_fx.write(
        &game_hud::screens::game_over::fx::Draws {
            plane,
            area,
            tuning: show.table().data().hud.result_banner,
            window_width: profile.window().size.width,
            outcome,
            shown: !features.result_aside(),
            now,
        },
        builder,
    );
}
