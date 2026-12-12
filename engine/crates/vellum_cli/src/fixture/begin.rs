//! Starting a fixture's game: its seeded deal between agents, or its board.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use vellum_session::{HandOver, Seat, SessionError, SessionId, Sessions, StartGame, StopsSetting};

use super::{Definition, board, other_of_two, start_decks};
use crate::Catalog;
use crate::boards::{self, Shared};

/// Starts the fixture's game in `sessions`: its seeded deal, or its board, whose scripts
/// report to `progress` and whose thread owns `guard`; the guard back if nothing owns it. A
/// fixture with clicks hands its human seat over once `at_stop` says the view last sent was
/// its stop.
#[expect(
    clippy::too_many_arguments,
    reason = "each is one part of the game to start"
)]
pub(super) fn start(
    catalog: &'static Catalog,
    def: &Definition,
    seed: Option<u64>,
    sessions: &Sessions,
    human: Seat,
    progress: &Shared,
    at_stop: &Arc<AtomicBool>,
    guard: crate::panics::Guard,
) -> Result<(SessionId, Option<crate::panics::Guard>), String> {
    let mut guard = Some(guard);
    let stops = def.stops.unwrap_or(StopsSetting::SMART);
    let started: Result<SessionId, SessionError> = match (&def.board, seed, &def.decks, &def.agents)
    {
        (None, Some(seed), Some(decks), Some(agents)) => {
            let (format, decks) = start_decks(catalog, decks)?;
            let start = StartGame {
                format,
                seed,
                decks: decks.into(),
                human: Some(human),
                agents: StartGame::others(
                    2,
                    Some(human),
                    agents[other_of_two(human).index()].clone(),
                ),
                stops,
                sideboards: Vec::new(),
            };
            let stand_in = &agents[human.index()];
            if def.clicks.is_empty() {
                sessions.start_game(&start, Some(stand_in))
            } else {
                // Its clicks are the human's answers from the stop on.
                let stopped = Arc::clone(at_stop);
                let hand_over = Box::new(move || stopped.load(Ordering::SeqCst)) as HandOver;
                sessions.start_game_handing_over(&start, stand_in, hand_over)
            }
        }
        (Some(name), None, None, None) => {
            let board = boards::named(name)?;
            let guard = guard.take().expect("the guard is given once");
            Ok(board::start_board(
                catalog,
                board::Start {
                    board,
                    sessions,
                    human,
                    progress,
                    clicks: !def.clicks.is_empty(),
                    at_stop,
                    stops,
                    guard,
                },
            )?)
        }
        _ => {
            return Err("a fixture has a seed, decks and agents, or a board".to_owned());
        }
    };
    Ok((started.map_err(|e| e.to_string())?, guard))
}
