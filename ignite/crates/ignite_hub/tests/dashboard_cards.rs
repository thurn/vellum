//! The Cards page against a temporary repository: it counts one file per card at `staging`'s
//! tip and rebuilds the earlier counts from the commits' times.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use rusqlite::Connection;

use ignite_core::cards::{Bar, Cards, Fileless, Goal, Sets};
use ignite_core::time::Timestamp;
use ignite_hub::card_counts::CardFiles;
use ignite_hub::dashboard::serve::{Site, serve_with};
use ignite_hub::routes::Request;
use ignite_store::hub;

/// 4 AM Pacific.
const NOW: &str = "2026-12-06T12:00:00.000Z";

/// A checkout whose `staging` was last fetched at the newest commit made here.
struct Repo(PathBuf);

impl Repo {
    fn new(name: &str) -> Repo {
        let path = ignite_core::test_files::temp_dir()
            .join(format!("ignite-hub-cards-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        let repo = Repo(path);
        repo.git(&["init", "--quiet"], NOW);
        repo
    }

    fn git(&self, args: &[&str], at: &str) {
        let out = Command::new("git")
            .current_dir(&self.0)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .env("GIT_COMMITTER_DATE", at)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }

    fn add(&self, file: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, file).unwrap();
    }

    /// Lands every change in the directory on `staging` at `at`.
    fn land(&self, at: &str) {
        self.git(&["add", "--all"], at);
        self.git(&["commit", "--quiet", "-m", "land"], at);
        self.git(&["update-ref", "refs/remotes/origin/staging", "HEAD"], at);
    }

    fn files(&self) -> CardFiles {
        self.files_and(None)
    }

    fn files_and(&self, fileless: Option<Fileless>) -> CardFiles {
        self.files_with(fileless, None)
    }

    fn files_with(&self, fileless: Option<Fileless>, goal: Option<Goal>) -> CardFiles {
        CardFiles::new(
            self.0.clone(),
            "origin".to_owned(),
            "staging".to_owned(),
            Cards {
                files: vec![
                    ":(glob)new/*/*.rs".to_owned(),
                    ":(glob)old/*/*.rs".to_owned(),
                ],
                fileless,
                goal,
                note: "One file per card.".to_owned(),
                sets: Some(Sets {
                    label: "sets".to_owned(),
                    bars: vec![
                        bar("playable", "Playable sets"),
                        bar("proven", "Proven sets"),
                    ],
                }),
            },
        )
    }
}

fn bar(name: &str, heading: &str) -> Bar {
    Bar {
        name: name.to_owned(),
        heading: heading.to_owned(),
        note: format!("What {name} means."),
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn page(conn: &Connection, files: Option<&CardFiles>, range: Option<&str>) -> String {
    let request = Request {
        method: "GET".to_owned(),
        path: "/cards".to_owned(),
        query: range
            .map(|range| ("range".to_owned(), range.to_owned()))
            .into_iter()
            .collect(),
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let site = Site {
        project: "proj",
        cards: files,
        ..Site::default()
    };
    let reply = serve_with(conn, &request, &site, Timestamp::parse(NOW).unwrap()).unwrap();
    assert_eq!(reply.status, 200);
    String::from_utf8(reply.body).unwrap()
}

#[test]
fn each_range_shows_the_counts_that_the_history_of_staging_gives() {
    let repo = Repo::new("ranges");
    repo.add("old/lea/a.rs");
    repo.add("old/lea/b.rs");
    repo.add("old/lib.rs");
    repo.land("2026-10-01T12:00:00Z");
    // The directory moves: no card is added.
    fs::rename(repo.0.join("old"), repo.0.join("new")).unwrap();
    repo.land("2026-11-20T12:00:00Z");
    repo.add("new/lea/c.rs");
    repo.add("new/lea/d.rs");
    repo.add("new/lea/e.rs");
    repo.land("2026-12-03T12:00:00Z");
    fs::remove_file(repo.0.join("new/lea/a.rs")).unwrap();
    repo.land("2026-12-06T09:30:00Z");

    let conn = hub::open_in_memory().unwrap();
    let files = repo.files();
    for (range, change) in [
        ("6h", "−1 in the last 6 hours"),
        ("24h", "−1 in the last 24 hours"),
        ("7d", "+2 in the last 7 days"),
        ("30d", "+2 in the last 30 days"),
    ] {
        let page = page(&conn, Some(&files), Some(range));
        assert!(page.contains("<span class=\"c-eff-value\">4</span>"));
        assert!(page.contains(change), "{range}: {page}");
        assert!(page.contains(&format!("?range={range}\" aria-current=\"true\"")));
    }
    let hours = page(&conn, Some(&files), Some("6h"));
    assert!(hours.contains("Sun Dec 6 1:25 AM: 5 cards"), "{hours}");
    assert!(hours.contains("Sun Dec 6 1:30 AM: 4 cards"), "{hours}");
    let month = page(&conn, Some(&files), Some("30d"));
    assert!(month.contains("Fri Nov 20 10:00 AM: 2 cards"), "{month}");
    assert!(month.contains("One file per card."));
    assert_eq!(
        page(&conn, Some(&files), Some("nonsense")),
        page(&conn, Some(&files), None)
    );
    assert!(page(&conn, Some(&files), None).contains("in the last 7 days"));
}

#[test]
fn a_landing_after_the_first_view_is_counted_by_the_next() {
    let repo = Repo::new("landing");
    repo.add("new/lea/a.rs");
    repo.land("2026-12-05T12:00:00Z");
    let conn = hub::open_in_memory().unwrap();
    let files = repo.files();
    assert!(page(&conn, Some(&files), None).contains("+1 in the last 7 days"));
    repo.add("new/lea/b.rs");
    repo.land("2026-12-06T11:00:00Z");
    assert!(page(&conn, Some(&files), None).contains("+2 in the last 7 days"));
}

#[test]
fn a_hub_without_card_files_says_so_and_every_page_links_it() {
    let conn = hub::open_in_memory().unwrap();
    let page = page(&conn, None, None);
    assert!(page.contains("No card files are configured"), "{page}");
    assert!(page.contains("href=\"/cards\""));
}

#[test]
fn cards_without_a_file_are_added_as_the_command_counts_them() {
    let repo = Repo::new("fileless");
    let counts = |now: u32| {
        format!(
            r#"[{{"at": "2026-11-01T00:00:00Z", "count": 10}},
                {{"at": "2026-12-05T12:00:00Z", "count": {now}}}]"#
        )
    };
    repo.add("new/lea/a.rs");
    fs::write(repo.0.join("counts.json"), counts(30)).unwrap();
    repo.land("2026-11-01T12:00:00Z");
    // `git show` stands in for the repository's script: it reads the counts at the tip.
    let words = |all: &[&str]| all.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    let files = repo.files_and(Some(Fileless {
        command: words(&["git", "show", "{tip}:counts.json"]),
        inputs: words(&["counts.json"]),
    }));
    let conn = hub::open_in_memory().unwrap();
    let week = page(&conn, Some(&files), None);
    assert!(
        week.contains("<span class=\"c-eff-value\">31</span>"),
        "{week}"
    );
    assert!(week.contains("+20 in the last 7 days"));
    assert!(week.contains("Sun Nov 29 4:00 AM: 11 cards"));

    // The command runs again once a file it depends on changes.
    fs::write(repo.0.join("counts.json"), counts(40)).unwrap();
    repo.land("2026-12-06T11:00:00Z");
    assert!(page(&conn, Some(&files), None).contains(">41</span>"));

    // When it fails, the page still counts the files and says what is missing.
    fs::remove_file(repo.0.join("counts.json")).unwrap();
    repo.land("2026-12-06T11:30:00Z");
    let failed = page(&conn, Some(&files), None);
    assert!(
        failed.contains("<span class=\"c-eff-value\">1</span>"),
        "{failed}"
    );
    assert!(failed.contains("Cards without a file are missing"));
}

#[test]
fn a_set_is_listed_at_each_bar_whose_epic_is_closed() {
    let repo = Repo::new("sets");
    repo.add("new/lea/a.rs");
    repo.land("2026-12-05T12:00:00Z");
    let files = repo.files();
    let conn = hub::open_in_memory().unwrap();
    let insert = |id: &str, title: &str, kind: &str, labels: &str, closed: Option<&str>| {
        conn.execute(
            "INSERT INTO tickets (id, title, type, status, labels, created_at, updated_at,
                                  created_by, closed_at, version)
             VALUES (?1, ?2, ?3, ?4, ?5, '2026-11-01T00:00:00.000Z',
                     '2026-11-01T00:00:00.000Z', 'x', ?6, 1)",
            (
                id,
                title,
                kind,
                closed.map_or("open", |_| "closed"),
                labels,
                closed,
            ),
        )
        .unwrap();
    };
    let sets = r#"["sets"]"#;
    // 11 PM on Dec 3 in Pacific time.
    let (early, late) = ("2026-12-04T07:00:00.000Z", "2026-12-05T20:00:00.000Z");
    insert("EAAAA", "Alpha (lea), playable", "epic", sets, Some(early));
    insert(
        "EBBBB",
        "Fire & Ice (fai), playable",
        "epic",
        sets,
        Some(late),
    );
    insert("ECCCC", "Gamma (gam), playable", "epic", sets, None);
    insert("EDDDD", "Delta (del), playable", "epic", "[]", Some(late));
    insert("TEEEE", "Echo (ech), playable", "task", sets, Some(late));

    let none_proven = page(&conn, Some(&files), None);
    let (playable, proven) = none_proven.split_once("Proven sets").unwrap();
    let (_, playable) = playable.split_once("Playable sets").unwrap();
    assert!(playable.contains("What playable means."), "{playable}");
    let newer = playable.find("Fire &amp; Ice (fai)<").unwrap();
    let older = playable.find("Alpha (lea)<").unwrap();
    assert!(newer < older, "{playable}");
    assert!(playable.contains("href=\"/EAAAA\""), "{playable}");
    assert!(playable.contains("Dec 3<"), "{playable}");
    for absent in ["Gamma", "Delta", "Echo"] {
        assert!(!none_proven.contains(absent), "{absent}: {none_proven}");
    }
    assert!(proven.contains("No sets yet."), "{proven}");

    insert("EFFFF", "Alpha (lea), proven", "epic", sets, Some(late));
    let page = page(&conn, Some(&files), None);
    let (playable, proven) = page.split_once("Proven sets").unwrap();
    assert!(playable.contains("Alpha (lea)<"), "{playable}");
    assert!(proven.contains("Alpha (lea)<"), "{proven}");
    assert!(!proven.contains("No sets yet."), "{proven}");
}

#[test]
fn the_goal_is_counted_on_its_schedule_and_outlives_a_failed_run() {
    let repo = Repo::new("goal");
    repo.add("new/lea/a.rs");
    repo.add("new/lea/b.rs");
    fs::write(
        repo.0.join("goal.json"),
        r#"{"count": 1200, "outside": 1}"#,
    )
    .unwrap();
    repo.land("2026-12-05T12:00:00Z");
    // `git show` stands in for the repository's script.
    let command = ["git", "show", "{tip}:goal.json"];
    let files = repo.files_with(
        None,
        Some(Goal {
            command: command.iter().map(|word| (*word).to_owned()).collect(),
            every_hours: 24,
            note: "Every printed card.".to_owned(),
        }),
    );
    let conn = hub::open_in_memory().unwrap();
    let show = || page(&conn, Some(&files), None);
    let after = |hours: f64| {
        let at = Timestamp::parse(NOW).unwrap().plus_seconds(hours * 3600.0);
        files.goal().unwrap().refresh(at);
        show()
    };
    assert!(show().contains("The goal is being counted."));

    let first = after(0.0);
    assert!(first.contains(">2</span><span class=\"c-eff-change\">of 1,200<"), "{first}");
    assert!(first.contains(
        "1,199 left to implement. 1 implemented card is outside the goal. \
         Every printed card. Counted Sun Dec 6 4:00 AM."
    ));

    // New cards are released, and count once the next run is due.
    fs::write(repo.0.join("goal.json"), r#"{"count": 1300}"#).unwrap();
    repo.land("2026-12-06T11:00:00Z");
    assert!(after(23.0).contains("of 1,200<"));
    let next = after(24.0);
    assert!(next.contains("of 1,300<"), "{next}");
    assert!(next.contains("1,298 left to implement. Every"), "{next}");

    // A failed run leaves the last number, says why, and is tried again within an hour.
    fs::remove_file(repo.0.join("goal.json")).unwrap();
    repo.land("2026-12-06T11:30:00Z");
    let failed = after(48.0);
    assert!(failed.contains("of 1,300<"), "{failed}");
    assert!(failed.contains("The goal could not be counted"), "{failed}");
    fs::write(repo.0.join("goal.json"), r#"{"count": 1400}"#).unwrap();
    repo.land("2026-12-06T11:45:00Z");
    let again = after(49.0);
    assert!(again.contains("of 1,400<"), "{again}");
    assert!(!again.contains("could not be counted"), "{again}");
}
