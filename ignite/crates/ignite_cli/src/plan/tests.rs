//! The plan check against seeded graphs, with no hub.

use ignite_core::design::{Overlap, overlaps};
use ignite_core::ids::Seq;
use ignite_core::plan::Plan;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::tickets::{
    Edge, EdgeKind, Graph, GraphTicket, Status, Ticket, TicketType,
};
use serde_json::json;

use super::{Graphs, keep_new};

const EPIC: &str = "ig9a";

fn ticket(id: &str, parent: &str, body: &str, labels: &[&str]) -> Ticket {
    serde_json::from_value(json!({
        "id": id, "parent": (!parent.is_empty()).then_some(parent), "next_child": 1, "title": id, "body": body,
        "type": "task", "status": "open", "priority": 2, "assignee": null,
        "labels": labels, "defer_until": null, "close_reason": null,
        "created_at": "2026-11-18T00:00:00.000Z", "created_by": "t",
        "updated_at": "2026-11-18T00:00:00.000Z", "closed_at": null, "version": 1,
    }))
    .unwrap()
}

fn edge(src: &str, dst: &str) -> Edge {
    serde_json::from_value(json!({"src": src, "dst": dst})).unwrap()
}

fn id(n: u32) -> String {
    format!("{EPIC}.{n}")
}

fn plan(tickets: &[Ticket], everything: &[Ticket], edges: &[Edge], ready: &[String]) -> Plan {
    let epic = everything
        .iter()
        .find(|t| t.id.as_str() == EPIC)
        .cloned()
        .unwrap_or_else(|| {
            let mut epic = ticket(EPIC, "", "", &[]);
            epic.ticket_type = TicketType::Epic;
            epic
        });
    let graph = Graph {
        tickets: everything
            .iter()
            .filter(|t| t.status != Status::Closed)
            .map(|t| GraphTicket {
                ticket: t.clone(),
                ready: ready.iter().any(|id| id == t.id.as_str()),
                blocked_by: vec![],
            })
            .collect(),
        edges: edges.to_vec(),
        seq: Seq(0),
    };
    Plan::new(
        epic,
        tickets.to_vec(),
        graph,
        std::iter::once("jarvis".to_owned()),
        std::iter::once("claude".to_owned()),
    )
}

fn report(tickets: &[Ticket], edges: &[Edge], ready: &[String]) -> Vec<String> {
    full_report(tickets, edges, ready)
        .into_iter()
        .filter(|line| !line.starts_with("agent effort") && !line.starts_with("needs estimate"))
        .collect()
}

fn full_report(tickets: &[Ticket], edges: &[Edge], ready: &[String]) -> Vec<String> {
    Graphs {
        plan: &plan(tickets, tickets, edges, ready),
        repository: None,
    }
    .reply()
    .text
    .lines()
    .map(str::to_owned)
    .collect()
}

#[test]
fn the_forecast_includes_closed_reviews_reserves_and_flags_missing_leaf_estimates() {
    let mut review = ticket(&id(1), EPIC, "Review the next phase", &[]);
    review.status = Status::Closed;
    review.estimate_minutes = Some(15);
    review.unfiled_minutes = Some(240);
    let mut build = ticket(&id(2), EPIC, "Implement the first phase", &[]);
    build.estimate_minutes = Some(90);
    let mut phase = ticket(&id(3), EPIC, "Phase two", &[]);
    phase.ticket_type = TicketType::Milestone;
    let verify = ticket(&id(4), EPIC, "Verify the outcome", &[]);
    let lines = full_report(&[review, build, phase, verify], &[], &[]);
    assert_eq!(
        lines[2..4],
        [
            "agent effort   5h 30m estimated left · 4h unfiled · 1 unestimated ticket",
            "needs estimate .4",
        ]
    );
}

#[test]
fn a_seeded_epic_reproduces_the_documents_example_line_for_line() {
    let tickets: Vec<Ticket> = (1..=41)
        .map(|n| {
            let body = match n {
                19 | 27 => "Nothing to read.".to_owned(),
                7 => "Edits `crates/seven.rs`.".to_owned(),
                12 => "Edits `crates/twelve.rs`.".to_owned(),
                _ => "Edits `crates/shared.rs`.".to_owned(),
            };
            let labels: &[&str] = if n == 31 || n == 33 {
                &["lane:replay"]
            } else {
                &[]
            };
            ticket(&id(n), EPIC, &body, labels)
        })
        .collect();
    let mut edges: Vec<Edge> = [(4, 1), (9, 4), (15, 9), (22, 15), (30, 22)]
        .iter()
        .map(|&(a, b)| edge(&id(a), &id(b)))
        .collect();
    edges.push(edge(&id(12), &id(7)));
    let ready: Vec<String> = (1..=41)
        .filter(|n| ![4, 9, 15, 22, 30, 12].contains(n))
        .take(17)
        .map(id)
        .collect();
    assert_eq!(
        report(&tickets, &edges, &ready),
        [
            "tickets        41, ready at the start 17",
            "longest chain  6: ig9a.1 > .4 > .9 > .15 > .22 > .30",
            "suspect edge   .12 depends on .7, and they name no file in common",
            "no files       .19, .27 name no files to read",
            "lane           lane:replay holds .31 and .33, which do not depend on each other",
        ]
        .map(|line| line.replace("ig9a.1 >", "Tig9a.1 >"))
    );
}

#[test]
fn a_clean_epic_reports_only_its_shape() {
    let tickets = [
        ticket(&id(1), EPIC, "`a/x.rs`", &["lane:one"]),
        ticket(&id(2), EPIC, "`a/x.rs`", &["lane:one"]),
    ];
    let edges = [edge(&id(2), &id(1))];
    assert_eq!(
        report(&tickets, &edges, &[id(1)]),
        [
            "tickets        2, ready at the start 1",
            "longest chain  2: Tig9a.1 > .2"
        ]
    );
}

#[test]
fn unknown_machine_and_provider_pins_are_reported() {
    let tickets = [
        ticket(
            &id(1),
            EPIC,
            "`a.rs`",
            &["machine:cygnus", "provider:codex"],
        ),
        ticket(
            &id(2),
            EPIC,
            "`a.rs`",
            &["machine:jarvis", "provider:claude"],
        ),
        ticket(&id(3), EPIC, "`a.rs`", &["needs:person"]),
        ticket("ig9a.1.1", &id(1), "`a.rs`", &["provider:CLAUDE"]),
    ];
    let lines = report(&tickets, &[], &[]);
    assert_eq!(
        lines[2..],
        [
            "no machine     .1 is pinned to cygnus, which the fleet does not know",
            "no provider    .1 is pinned to codex, which the fleet does not know",
            "no machine     .1.1 is pinned to cygnus, which the fleet does not know",
        ]
    );
}

#[test]
fn a_dependency_on_an_epic_a_report_with_dependents_and_a_moved_ticket_each_get_a_line() {
    let mut sub = ticket(&id(1), EPIC, "`a.rs`", &[]);
    sub.next_child = 2;
    let child = ticket("ig9a.1.1", &id(1), "`a.rs`", &[]);
    let measure = ticket(&id(2), EPIC, "`a.rs`", &["report"]);
    let user = ticket(&id(3), EPIC, "`a.rs`", &[]);
    let waiter = ticket(&id(4), EPIC, "`a.rs`", &[]);
    // Created under another epic, then moved here.
    let moved = ticket("other.5", EPIC, "`a.rs`", &[]);
    let other = ticket("other", "", "", &[]);
    let tickets = [sub, child, measure, user, waiter, moved];
    let mut everything = tickets.to_vec();
    everything.push(other);
    let edges = [
        edge(&id(4), &id(1)),
        edge(&id(3), &id(2)),
        edge("ig9a.1.1", &id(2)),
    ];
    let lines = Graphs {
        plan: &plan(&tickets, &everything, &edges, &[]),
        repository: None,
    }
    .reply()
    .text;
    let lines: Vec<_> = lines.lines().collect();
    assert_eq!(
        lines[4..],
        [
            "epic edge      .4 depends on the epic .1; depend on the ticket that needs its result",
            "report         .2 is labeled report, and .3 and .1.1 depend on it",
            "moved in       Tother.5 was moved in from the open epic Tother",
        ]
    );
}

#[test]
fn a_files_line_names_files_short_paths_resolve_and_missing_paths_are_reported() {
    let repository = super::Repository {
        root: ignite_core::test_files::temp_dir().join("ignite-plan-no-such-checkout"),
        tracked: ["rust/client/crates/game_scene/src/style.rs", "tools/b.py"]
            .map(str::to_owned)
            .to_vec(),
    };
    // .1 names its files without backquotes, one by a short path; .2 names the full path and
    // depends on .1, so the two share a file once the short path resolves.
    let tickets = [
        ticket(
            &id(1),
            EPIC,
            "Files: game_scene/src/style.rs, tools/b.py",
            &[],
        ),
        ticket(
            &id(2),
            EPIC,
            "Edit `rust/client/crates/game_scene/src/style.rs` and `tools/gone.py`, \
             not `ticket.body`, and write `$CACHE/x.json`, `data/<target>.json` and `game_scene/src/...`.",
            &[],
        ),
    ];
    let edges = [edge(&id(2), &id(1))];
    let lines = Graphs {
        plan: &plan(&tickets, &tickets, &edges, &[id(1)]),
        repository: Some(&repository),
    }
    .reply()
    .text;
    let lines: Vec<_> = lines.lines().collect();
    assert_eq!(
        lines[4..],
        ["missing file   .2 names tools/gone.py, which does not exist"]
    );
}

#[test]
fn plan_check_points_to_the_crate_for_a_missing_edit_path() {
    let repository = super::Repository {
        root: ignite_core::test_files::temp_dir().join("ignite-plan-no-such-checkout"),
        tracked: [
            "client/crates/game_hud/src/prompts/number/view.rs",
            "client/crates/shared/src/lib.rs",
            "engine/crates/shared/src/lib.rs",
        ]
        .map(str::to_owned)
        .to_vec(),
    };
    let tickets = [
        ticket(&id(1), EPIC, "Edit crates: game_hud, shared, missing", &[]),
        ticket(
            &id(2),
            EPIC,
            "Edit crates: game_hud, shared\n\
             Files: game_hud/src/prompts/number/view.rs, engine/crates/shared/src/lib.rs",
            &[],
        ),
        ticket(&id(3), EPIC, "Review the `game_hud` replay.", &[]),
    ];
    let report = Graphs {
        plan: &plan(&tickets, &tickets, &[], &[]),
        repository: Some(&repository),
    }
    .reply();
    assert_eq!(report.exit, Exit::Success);
    assert_eq!(
        report
            .text
            .lines()
            .filter(|line| line.starts_with("crate path"))
            .collect::<Vec<_>>(),
        [
            "crate path     .1 declares game_hud. Name a file to edit under client/crates/game_hud/.",
            "crate path     .1 declares missing. Name a file to edit with a repository-relative path in that crate.",
            "crate path     .1 declares shared. Name a file to edit under client/crates/shared/ or engine/crates/shared/.",
        ]
    );
}

#[test]
fn a_plan_with_an_external_blocker_fails_and_names_the_edge() {
    let mut epic = ticket(EPIC, "", "", &[]);
    epic.ticket_type = TicketType::Epic;
    let mut nested = ticket(&id(1), EPIC, "", &[]);
    nested.ticket_type = TicketType::Epic;
    let work = ticket("ig9a.1.1", &id(1), "`a.rs`", &[]);
    let sibling = ticket(&id(2), EPIC, "`a.rs`", &[]);
    let mut finished = ticket(&id(3), EPIC, "`a.rs`", &[]);
    finished.status = Status::Closed;
    let outside = ticket("TOTHER", "", "", &[]);
    let unrelated = ticket("TNEAR", "", "", &[]);
    let tickets = [nested, work, sibling, finished];
    let mut everything = tickets.to_vec();
    everything.extend([epic, outside, unrelated]);
    let mut edges = vec![
        edge("ig9a.1.1", &id(2)),
        Edge {
            kind: EdgeKind::Related,
            ..edge("ig9a.1.1", "TNEAR")
        },
        edge(&id(3), "TOTHER"),
        edge("TNEAR", &id(2)),
    ];
    let reply = |edges: &[Edge]| {
        Graphs {
            plan: &plan(&tickets, &everything, edges, &[]),
            repository: None,
        }
        .reply()
    };
    // An external edge the user approved is the user's choice, so the plan still passes.
    edges.push(Edge {
        external: true,
        ..edge(&id(2), "TOTHER")
    });
    assert_eq!(reply(&edges).exit, Exit::Success);
    edges.push(edge("ig9a.1.1", "TOTHER"));
    let failed = reply(&edges);
    assert_eq!(failed.exit, Exit::CheckFailed);
    assert_eq!(
        failed
            .text
            .lines()
            .filter(|line| line.starts_with("external edge"))
            .collect::<Vec<_>>(),
        ["external edge  Tig9a.1.1 depends on TOTHER outside epic Tig9a"]
    );
}

#[test]
fn the_plan_counts_closed_reserves_without_sending_closed_or_unrelated_tickets() {
    let mut epic = ticket(EPIC, "", "", &[]);
    epic.ticket_type = TicketType::Epic;
    epic.status = Status::Closed;
    let open = ticket(&id(1), EPIC, "", &[]);
    let mut closed = ticket(&id(2), EPIC, "", &[]);
    closed.status = Status::Closed;
    closed.unfiled_minutes = Some(120);
    let elsewhere = ticket("TOTHER", "", "", &[]);
    let input = plan(
        &[open.clone(), closed],
        &[epic, open, elsewhere],
        &[],
        &[id(1), "TOTHER".into()],
    );
    assert_eq!(input.epic.as_str(), EPIC);
    let ids: Vec<&str> = input.tickets.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, [id(1)]);
    assert_eq!(input.ready, 1);
    assert!(input.forecast.contains("2h unfiled"));
    assert!(!serde_json::to_string(&input).unwrap().contains("TOTHER"));
}

/// Two set epics whose designs both add `Filter::Blocked`, each used by one ticket, and the
/// report of the first after `change` edits the second's ticket or the edges.
fn paired_sets(change: impl FnOnce(&mut Ticket, &mut Vec<Edge>)) -> (Vec<String>, Vec<Overlap>) {
    let set = |id: &str| {
        let mut epic = ticket(id, "", "", &[]);
        epic.ticket_type = TicketType::Epic;
        epic
    };
    let design = "## common. Rules\nCite `Zone::Shared`.\n\n\
                  ## blocks. Blocking\nAdd `vellum::Filter::Blocked`.\n";
    let (own_epic, other_epic) = (set(EPIC), set("ig9b"));
    let own = ticket(&id(1), EPIC, "`a.rs`", &["design:blocks"]);
    let mut other = ticket("ig9b.4", "ig9b", "`a.rs`", &["design:blocks"]);
    let mut edges = Vec::new();
    change(&mut other, &mut edges);
    let graph = Graph {
        tickets: [&own_epic, &other_epic, &own, &other]
            .into_iter()
            .filter(|t| t.status != Status::Closed)
            .map(|t| GraphTicket {
                ticket: t.clone(),
                ready: false,
                blocked_by: vec![],
            })
            .collect(),
        edges,
        seq: Seq(0),
    };
    let designs = [&own_epic, &other_epic]
        .map(|epic| (epic.id.clone(), design.to_owned()))
        .into();
    let found = overlaps(&own_epic, &graph, &designs);
    let mut input = plan(
        std::slice::from_ref(&own),
        &[own_epic, own.clone()],
        &[],
        &[],
    );
    input.overlaps.clone_from(&found);
    let lines = Graphs {
        plan: &input,
        repository: None,
    }
    .reply()
    .text
    .lines()
    .filter(|line| line.starts_with("claimed twice"))
    .map(str::to_owned)
    .collect();
    (lines, found)
}

#[test]
fn a_new_entry_that_two_sets_claim_names_both_tickets() {
    let (lines, _) = paired_sets(|_, _| {});
    assert_eq!(
        lines,
        [
            "claimed twice  Filter::Blocked is new in the designs of both .1 and Tig9b.4, \
          and neither depends on the other"
        ]
    );
}

#[test]
fn a_dependency_a_closed_owner_or_an_existing_entry_is_no_duplicate() {
    let (lines, _) = paired_sets(|_, edges| {
        edges.push(Edge {
            external: true,
            ..edge(&id(1), "ig9b.4")
        });
    });
    assert!(lines.is_empty(), "{lines:?}");
    let (lines, _) = paired_sets(|other, _| other.status = Status::Closed);
    assert!(lines.is_empty(), "{lines:?}");
    let (_, mut found) = paired_sets(|_, _| {});
    keep_new(&mut found, |name| name == "Filter::Blocked");
    assert!(found.is_empty(), "{found:?}");
}
