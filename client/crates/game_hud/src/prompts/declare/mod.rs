//! The prompt shape `Declare`: objects each aimed at something, the attackers and what each
//! attacks, or the blockers and the attacker each blocks.
//!
//! A creature is clicked where it lies (`Client::frame` sends `Click::On` for it), and a player
//! through their life total while the prompt marks them (`CountFloats`): the session takes a
//! click on a creature as declaring it or taking it back, and one on what creatures awaiting
//! their aim can be aimed at as aiming them, and its reply brings the declaration as it now
//! stands. What can be declared, what is and what can be aimed at wear the marks the session
//! sends. Each creature declared and aimed gets a line to what it is aimed at, where the
//! session says lines are drawn (`lined`), which the client begins and ends itself (`own`), as
//! the web interface's `#mark` in `ui/src/stage/prompt.ts` does. While creatures await their
//! aim, a line runs from each to the mouse (`Client::set_aims`), as the web's `Aim`
//! (`ui/src/stage/Aim.tsx`) draws it. The buttons are the session's, in its order: All Attack
//! declares every creature that can attack, and the decline takes the declaration back or
//! declares none.

use vellum_protocol::prompt::ShapeBody;
use vellum_protocol::script::{Arrow, Subject};

use super::{Shown, Steps, begin_spans, end_spans, mark_spans};
use game_play::light::{ArrowSpan, Span};
use game_table::table::AttackChoice;

/// Makes what the table shows for the declaration `shown` replace what it showed for `was`, as
/// one beat: the marks and lines `was` drew and `shown` does not end, then those new in `shown`
/// begin. Allocates nothing.
pub(super) fn own(shown: Option<Shown>, was: Option<Shown>, steps: &mut Steps) {
    // A selected creature may still need a defender. Only completed attack pairs get
    // chevrons, including attacks at a player for which no line is drawn.
    let (pairs, awaiting) = match shown.map(|shown| &shown.prompt.body) {
        Some(ShapeBody::Declare {
            arrow: Arrow::Attack,
            pairs,
            aiming,
            ..
        }) => (pairs.as_slice(), aiming.as_slice()),
        _ => (&[][..], &[][..]),
    };
    let pending = awaiting.iter().map(|&slot| (slot, AttackChoice::Pending));
    let assigned = pairs.iter().map(|pair| (pair.from, AttackChoice::Assigned));
    steps.lit.set_attacks(pending.chain(assigned));
    end_spans(spans, shown, was, steps);
    begin_spans(spans, shown, was, steps);
}

/// The spans the table draws for `prompt`, as `Prompts.#mark` does: each of its marks, and,
/// where its lines are drawn, a line from each creature declared to what it is aimed at. At a
/// table of two none runs to a player: Arena's attacker at a player shows only its chevron
/// (`IEXcjBn3BXk 22:16.53`), as the script that declares it draws no line either. In a game of
/// more than two players a line runs to the player too, so that each attacker shows which
/// opponent it attacks, as the script's lines do once the attack is declared.
fn spans(prompt: Option<Shown<'_>>) -> impl Iterator<Item = Span> + '_ {
    prompt.into_iter().flat_map(|shown| {
        let to_players = shown.view.is_some_and(|view| view.players.seats.len() > 2);
        let lines = match &shown.prompt.body {
            ShapeBody::Declare {
                arrow,
                pairs,
                lined: true,
                ..
            } => Some((*arrow, pairs)),
            _ => None,
        };
        let lines = lines.into_iter().flat_map(move |(arrow, pairs)| {
            pairs
                .iter()
                .filter(move |pair| to_players || !matches!(pair.to, Subject::Player { .. }))
                .map(move |pair| {
                    Span::Arrow(ArrowSpan {
                        arrow,
                        from: Subject::Object { slot: pair.from },
                        to: pair.to,
                        lane: 0,
                    })
                })
        });
        mark_spans(shown.prompt).chain(lines)
    })
}

mod view;

prompt_feature!(Declare, view::view, own);
