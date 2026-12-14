use super::super::*;
use crate::hub::open_in_memory;
use ignite_core::config::Candidate;
use ignite_core::tipround::shared::{NO_RESULT, Obstacle};

const PIN: &str = "8cd1bdce4";
const LIMIT_S: f64 = 180.0 * 60.0;
/// Candidate 8cd1bdce4 on 2026-12-13: jarvis asked for 78,904 macOS checks priced at 10,800 CPU
/// seconds, and the hub's records showed they used 3,879.
const MAC_CHECKS: usize = 78_904;
const MAC_ESTIMATE_S: f64 = 10_800.0;
const MAC_MEASURED_S: f64 = 3_879.0;
/// cygnus listed 41,577 Linux checks without a result, 2.19 million billion instructions. The tip
/// budget of 4,600 billion instructions, which the daemon's split applies while family shares
/// are off, selects 87 of them at their average cost, and the other 41,490 run after `master`
/// moves. So cygnus asks the hub for 87.
const LINUX_REQUIRED: usize = 87;
const LINUX_CHECK_S: f64 = 2.19e6 / 41_577.0 / ignite_core::score::BILLIONS_PER_CPU_SECOND;

fn sha(value: &str) -> Commit {
    Commit::new(value).unwrap()
}

fn setup(conn: &Connection, platform_shares: bool) {
    publish(
        conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                landings: 1,
                canonical_hosts: [(Os::Linux, "cygnus".into()), (Os::Macos, "jarvis".into())]
                    .into(),
                platform_shares,
                ..Candidate::default()
            },
            ..Policy::default()
        },
    )
    .unwrap();
    let seen = Timestamp::EPOCH.to_string();
    conn.execute(
        "INSERT INTO machines (id, name, os, cores, memory_mb, version, last_seen) VALUES
           ('m-jarvis','jarvis','macos',28,98304,'x',?1),
           ('m-cygnus','cygnus','linux',32,131072,'x',?1)",
        [seen],
    )
    .unwrap();
    accept(conn, &sha(PIN), Timestamp::EPOCH, false).unwrap();
}

fn poll(conn: &mut Connection) -> Option<Commit> {
    apply(
        conn,
        &Command::Poll {
            master: sha("aaaa"),
            staging: sha(PIN),
            platform: Os::Linux,
            history: vec![sha(PIN)],
            green: None,
            revert: false,
        },
        Timestamp::EPOCH.plus_seconds(60.0),
    )
    .unwrap()
    .selected
}

fn checks(prefix: &str, range: std::ops::Range<usize>, cpu_s: f64) -> Vec<(CheckName, f64)> {
    range
        .map(|i| (CheckName::new(format!("{prefix}:{i}")).unwrap(), cpu_s))
        .collect()
}

fn reserve(conn: &mut Connection, platform: Os, checks: Vec<(CheckName, f64)>) -> Reply {
    apply(
        conn,
        &Command::Reserve {
            commit: sha(PIN),
            platform,
            checks,
        },
        Timestamp::EPOCH,
    )
    .unwrap()
}

/// Records CPU seconds that a host's tip round spent on checks (`verb = 'tip'`).
fn spend(conn: &Connection, machine: &str, cpu_s: f64) {
    spend_verb(conn, machine, "tip", cpu_s);
}

/// Records CPU seconds that a host's tip round spent on `verb` (`"tip"` or `"build"`).
fn spend_verb(conn: &Connection, machine: &str, verb: &str, cpu_s: f64) {
    conn.execute(
        "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
         VALUES (?1,?2,'tip',0,0,?3,0,'x','now')",
        rusqlite::params![machine, verb, cpu_s],
    )
    .unwrap();
}

fn report(conn: &mut Connection, platform: Os, missing: u32) {
    let command = if missing == 0 {
        Command::Waiting {
            commit: sha(PIN),
            platform,
        }
    } else {
        Command::Blocked {
            commit: sha(PIN),
            platform,
            broken_build: false,
            obstacles: vec![Obstacle {
                check: CheckName::new("client-interface:0").unwrap(),
                cause: format!("{NO_RESULT}past the CPU budget"),
                inputs: Vec::new(),
                broken_green: false,
                infrastructure: false,
                repair: None,
            }],
            omitted: missing - 1,
        }
    };
    apply(conn, &command, Timestamp::EPOCH).unwrap();
}

fn state(conn: &Connection) -> State {
    meta::get::<State>(conn, KEY).unwrap().unwrap()
}

#[test]
fn the_8cd1bdce4_candidate_promotes_within_one_allowance_of_measured_cpu() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn, true);
    assert_eq!(poll(&mut conn), Some(sha(PIN)));

    // jarvis asks first, as it did. With no measured price yet, its estimate is taken at its
    // word, and with no word from cygnus yet the two hosts share the allowance equally.
    #[allow(clippy::cast_precision_loss)]
    let mac_check_s = MAC_ESTIMATE_S / MAC_CHECKS as f64;
    let mac = reserve(
        &mut conn,
        Os::Macos,
        checks("client-interface", 0..MAC_CHECKS, mac_check_s),
    );
    assert!(mac.shortfall.is_some());
    let first = mac.admitted;
    assert!(first > 0 && first < MAC_CHECKS);
    assert!(state(&conn).reserved_by[&Os::Macos] <= LIMIT_S / 2.0 + 1e-6);
    let linux = reserve(
        &mut conn,
        Os::Linux,
        checks("card-text", 0..LINUX_REQUIRED, LINUX_CHECK_S),
    );
    assert_eq!((linux.admitted, linux.shortfall), (LINUX_REQUIRED, None));

    #[allow(clippy::cast_precision_loss)]
    let mac_spent = MAC_MEASURED_S * first as f64 / MAC_CHECKS as f64;
    #[allow(clippy::cast_precision_loss)]
    let linux_spent = LINUX_CHECK_S * LINUX_REQUIRED as f64;
    spend(&conn, "m-jarvis", mac_spent);
    spend(&conn, "m-cygnus", linux_spent);
    report(&mut conn, Os::Linux, 0);
    report(
        &mut conn,
        Os::Macos,
        u32::try_from(MAC_CHECKS - first).unwrap(),
    );
    let measured = state(&conn).prices[&Os::Macos];
    assert!((measured - MAC_MEASURED_S / MAC_ESTIMATE_S).abs() < 1e-9);

    // Only the allowance ran out, so the same commit is cut again with a fresh one. The cache
    // keeps what jarvis verified, and the rest is priced at what jarvis measured.
    assert_eq!(poll(&mut conn), Some(sha(PIN)));
    let mac = reserve(
        &mut conn,
        Os::Macos,
        checks("client-interface", first..MAC_CHECKS, mac_check_s),
    );
    assert_eq!((mac.admitted, mac.shortfall), (MAC_CHECKS - first, None));
    let linux = reserve(&mut conn, Os::Linux, Vec::new());
    assert!(linux.shortfall.is_none());
    #[allow(clippy::cast_precision_loss)]
    spend(
        &conn,
        "m-jarvis",
        MAC_MEASURED_S * (MAC_CHECKS - first) as f64 / MAC_CHECKS as f64,
    );
    report(&mut conn, Os::Linux, 0);
    apply(
        &mut conn,
        &Command::Finished {
            commit: sha(PIN),
            platform: Os::Macos,
            broken_build: false,
        },
        Timestamp::EPOCH,
    )
    .unwrap();
    let status = status(&conn).unwrap().unwrap();
    assert!(status.blocked.is_none(), "{:?}", status.blocked);
    assert!(status.pinned.is_none());
    // Both rounds together measured about 69 CPU minutes of the 180.
    assert!(MAC_MEASURED_S + linux_spent < LIMIT_S);
}

#[test]
fn neither_host_can_reserve_the_whole_allowance() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn, true);
    assert_eq!(poll(&mut conn), Some(sha(PIN)));
    // cygnus has nothing to run, so its demand is nothing at all.
    assert!(
        reserve(&mut conn, Os::Linux, checks("unit", 0..1, 0.0))
            .shortfall
            .is_none()
    );
    let mac = reserve(
        &mut conn,
        Os::Macos,
        checks("client-interface", 0..200, 60.0),
    );
    assert!(mac.shortfall.is_some());
    let taken = state(&conn).reserved_by[&Os::Macos];
    assert!(taken < LIMIT_S * 0.9, "{taken}");
    // cygnus can still reserve what is left of its own share.
    let linux = reserve(&mut conn, Os::Linux, checks("unit", 1..10, 60.0));
    assert_eq!((linux.admitted, linux.shortfall), (9, None));
}

#[test]
fn without_platform_shares_one_host_may_still_take_the_whole_allowance() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn, false);
    assert_eq!(poll(&mut conn), Some(sha(PIN)));
    let mac = reserve(
        &mut conn,
        Os::Macos,
        checks("client-interface", 0..180, 60.0),
    );
    assert_eq!((mac.admitted, mac.shortfall), (180, None));
    assert!(
        reserve(&mut conn, Os::Linux, checks("unit", 0..1, 1.0))
            .shortfall
            .is_some()
    );
}

/// Runs one round of the pin in which jarvis estimates `estimate` CPU seconds and the records show
/// it spent `measured`. Returns what the hub reserved for it.
fn round(conn: &mut Connection, estimate: f64, measured: f64) -> f64 {
    if poll(conn).is_none() {
        let again = Command::Urgent {
            staging: None,
            commit: sha(PIN),
            reason: EarlyCut::Operator,
        };
        apply(conn, &again, Timestamp::EPOCH).unwrap();
        assert_eq!(poll(conn), Some(sha(PIN)));
    }
    let reply = reserve(
        conn,
        Os::Macos,
        checks("client-interface", 0..10, estimate / 10.0),
    );
    assert!(reply.shortfall.is_none());
    let reserved = state(conn).reserved_by[&Os::Macos];
    spend(conn, "m-jarvis", measured);
    report(conn, Os::Linux, 0);
    report(conn, Os::Macos, 1);
    // The finished host's reservation falls to what it measured.
    assert!((state(conn).reserved_by[&Os::Macos] - measured).abs() < 1e-9);
    reserved
}

#[test]
fn reservations_follow_the_measured_cost_down_and_up() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn, false);
    assert!((round(&mut conn, 1_000.0, 400.0) - 1_000.0).abs() < 1e-9);
    // Priced down to the measured 0.4 CPU seconds per estimated second.
    assert!((round(&mut conn, 1_000.0, 800.0) - 400.0).abs() < 1e-9);
    // 800 measured for 1,000 estimated raises the price to 0.8.
    assert!((state(&conn).prices[&Os::Macos] - 0.8).abs() < 1e-9);
    assert!((round(&mut conn, 1_000.0, 800.0) - 800.0).abs() < 1e-9);
}

#[test]
fn build_cpu_does_not_inflate_check_price_or_starve_queued_checks() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn, true);
    assert_eq!(poll(&mut conn), Some(sha(PIN)));

    // Round 1: cygnus reserves a small build phase, then spends 2,800 CPU seconds building.
    let linux_build = reserve(&mut conn, Os::Linux, checks("build", 0..1, 10.0));
    assert_eq!((linux_build.admitted, linux_build.shortfall), (1, None));
    spend_verb(&conn, "m-cygnus", "build", 2_800.0);

    // While cygnus builds, jarvis asks for a large forced-check batch plus queued work.
    // cygnus's small build-phase reservation must not let jarvis take almost the whole allowance.
    let mac = reserve(
        &mut conn,
        Os::Macos,
        checks("client-interface", 0..7_000, 1.0),
    );
    assert!(mac.shortfall.is_some());
    assert!(
        state(&conn).reserved_by[&Os::Macos] <= LIMIT_S / 2.0 + 1e-6,
        "jarvis reserved {} of {}",
        state(&conn).reserved_by[&Os::Macos],
        LIMIT_S
    );

    // cygnus now asks for 46 forced checks (27 s) followed by 200 queued checks (10 s each).
    let mut linux_checks = checks("forced", 0..46, 27.0 / 46.0);
    linux_checks.extend(checks("queued", 0..200, 10.0));
    let linux = reserve(&mut conn, Os::Linux, linux_checks);
    assert!(
        linux.admitted > 46,
        "cygnus was starved to only forced checks: admitted={}",
        linux.admitted
    );

    // cygnus spends 150 s on checks alongside its 2,800 s of builds, and both hosts settle.
    spend(&conn, "m-cygnus", 150.0);
    spend(&conn, "m-jarvis", 2_000.0);
    report(&mut conn, Os::Linux, 1);
    report(&mut conn, Os::Macos, 1);

    // Price reflects only check CPU (`verb = 'tip'`), never the 2,800 s of build CPU.
    let linux_price = state(&conn).prices[&Os::Linux];
    assert!(
        linux_price < 1.0,
        "build CPU inflated Linux check price to {linux_price}"
    );

    // Round 2: cygnus repeats the build phase and 2,800 s build; its settled full-pin demand
    // carries over and its clean check price admits all queued checks.
    assert_eq!(poll(&mut conn), Some(sha(PIN)));
    let linux_build = reserve(&mut conn, Os::Linux, checks("build", 0..1, 10.0));
    assert_eq!((linux_build.admitted, linux_build.shortfall), (1, None));
    spend_verb(&conn, "m-cygnus", "build", 2_800.0);
    let _mac = reserve(
        &mut conn,
        Os::Macos,
        checks("client-interface", 0..7_000, 1.0),
    );
    let mut linux_checks = checks("forced", 0..46, 27.0 / 46.0);
    linux_checks.extend(checks("queued", 0..200, 10.0));
    let linux = reserve(&mut conn, Os::Linux, linux_checks);
    assert_eq!(
        (linux.admitted, linux.shortfall),
        (246, None),
        "cygnus should admit all forced and queued checks on round 2"
    );
}

#[test]
fn legacy_build_inflated_prices_are_cleared_on_upgrade() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn, true);
    assert_eq!(poll(&mut conn), Some(sha(PIN)));
    // Simulate a hub state persisted before build CPU was excluded from check prices.
    let mut persisted = state(&conn);
    persisted.prices.insert(Os::Linux, 20.0);
    persisted.price_version = 0;
    meta::put(&conn, KEY, &persisted).unwrap();

    let reply = reserve(&mut conn, Os::Linux, checks("queued", 0..10, 100.0));
    assert_eq!((reply.admitted, reply.shortfall), (10, None));
    let updated = state(&conn);
    assert_eq!(updated.price_version, super::CHECK_ONLY_PRICES);
    assert!(!updated.prices.contains_key(&Os::Linux));
}

#[test]
fn an_offline_peer_does_not_hold_cpu_share() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn, true);
    let now = Timestamp::EPOCH.plus_seconds(crate::hub::fleet_settings::ONLINE_SECONDS + 60.0);
    conn.execute(
        "UPDATE machines SET last_seen = ?1 WHERE id = 'm-jarvis'",
        [now.to_string()],
    )
    .unwrap();
    let selected = apply(
        &mut conn,
        &Command::Poll {
            master: sha("aaaa"),
            staging: sha(PIN),
            platform: Os::Macos,
            history: vec![sha(PIN)],
            green: None,
            revert: false,
        },
        now,
    )
    .unwrap()
    .selected;
    assert_eq!(selected, Some(sha(PIN)));
    let reply = apply(
        &mut conn,
        &Command::Reserve {
            commit: sha(PIN),
            platform: Os::Macos,
            checks: checks("client-interface", 0..10_000, 1.0),
        },
        now,
    )
    .unwrap();
    assert_eq!((reply.admitted, reply.shortfall), (10_000, None));
}
