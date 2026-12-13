//! Charts rendered by Checks fragments.

use super::*;

#[test]
fn chart_helpers_draw_every_mark_with_its_hover_text() {
    let bars = charts::bar_list(
        &[
            ("first".to_owned(), 112.8, "first: 112.8 h".to_owned()),
            ("second".to_owned(), 8.25, "second: 8.3 h".to_owned()),
        ],
        "--act-compile",
        "h",
    );
    assert_eq!(titles(&bars), ["first: 112.8 h", "second: 8.3 h"]);
    assert!(
        bars.contains(">113 h</text>") && bars.contains(">8.2 h</text>"),
        "{bars}"
    );
    assert!(bars.contains("fill:var(--act-compile)"));

    let rows = charts::stacked_rows(
        &[StackRow {
            label: "Landing".to_owned(),
            sublabel: "ignite land".to_owned(),
            segments: vec![
                (452.0, "--act-compile", "Landing · Compiling".to_owned()),
                (0.0, "--act-run", "never drawn".to_owned()),
                (311.2, "--act-other", "Landing · Other".to_owned()),
            ],
        }],
        1400.0,
        "core-h",
    );
    assert_eq!(titles(&rows), ["Landing · Compiling", "Landing · Other"]);
    assert!(
        rows.contains(">763</text>") && rows.contains(">1,500 core-h</text>"),
        "{rows}"
    );

    let whole = charts::segmented(
        &[
            ("Compiling".to_owned(), 1660.0, "--act-compile"),
            ("Running checks".to_owned(), 1301.0, "--act-run"),
            ("Other".to_owned(), 15.0, "--act-other"),
        ],
        true,
    );
    assert_eq!(
        titles(&whole),
        [
            "Compiling\n1,660 · 56%",
            "Running checks\n1,301 · 44%",
            "Other\n15 · 1%"
        ]
    );
    assert!(whole.contains(">Compiling · 56%</span>") && !whole.contains(">Other ·"));
    assert!(!charts::segmented(&[("A".to_owned(), 1.0, "--act-run")], false).contains("<span"));

    let days = charts::columns(
        &[
            (
                "Dec 1".to_owned(),
                vec![(23.0, "--tone-green", "Dec 1 verified".to_owned())],
            ),
            (
                "Dec 2".to_owned(),
                vec![
                    (16.0, "--tone-green", "Dec 2 verified".to_owned()),
                    (16.0, "--tone-red", "Dec 2 failed".to_owned()),
                ],
            ),
        ],
        0.0,
    );
    assert_eq!(
        titles(&days),
        ["Dec 1 verified", "Dec 2 verified", "Dec 2 failed"]
    );
    assert!(days.contains(">Dec 2</text>"));

    let strip = charts::dot_strip(
        &["2026-12-01".to_owned(), "2026-12-02".to_owned()],
        &[("2026-12-02".to_owned(), 3), ("2026-11-01".to_owned(), 9)],
    );
    assert_eq!(titles(&strip), ["2026-12-02: 3"]);

    assert_eq!(
        titles(&charts::spark(&[3.0, 9.0, 4.0])),
        ["3 values, the last 4.0"]
    );
    assert!(charts::spark(&[7.0]).contains("<circle"));
    assert!(!charts::spark(&[7.0]).contains("<polyline"));
    assert!(charts::spark(&[]).is_empty());

    let round = charts::lanes(
        &[(
            "rust".to_owned(),
            vec![
                (0.0, 18.0, "--act-wait", "rust · Waiting".to_owned()),
                (36.0, 204.0, "--act-compile", "rust · Building".to_owned()),
            ],
        )],
        720.0,
        Some((438.0, "master moves · 7.3 min".to_owned())),
    );
    assert_eq!(titles(&round), ["rust · Waiting", "rust · Building"]);
    assert!(round.contains(">master moves · 7.3 min</text>") && round.contains(" min</text>"));
}

#[test]
fn the_scatter_marks_costly_points_that_caught_nothing_and_keeps_labels_apart() {
    let point = |label: &str, x: f64, y: f64| Point {
        label: label.to_owned(),
        x,
        y,
        count: 100.0,
        title: format!("{label}: {x} core-h, {y} bugs"),
    };
    let chart = charts::scatter_log(
        &[
            point("cheap", 5.0, 40.0),
            point("costly", 300.0, 0.0),
            point("twin-a", 50.0, 10.0),
            point("twin-b", 50.0, 10.0),
            point("idle", 2.0, 0.0),
        ],
        "core-hours per week (log scale) →",
        "bugs caught (log scale) ↑",
    );
    assert_eq!(
        titles(&chart),
        [
            "cheap: 5 core-h, 40 bugs",
            "costly: 300 core-h, 0 bugs",
            "twin-a: 50 core-h, 10 bugs",
            "twin-b: 50 core-h, 10 bugs",
            "idle: 2 core-h, 0 bugs",
        ]
    );
    assert!(chart.contains("c-chart-band"));
    // Only the point past the median cost on the zero row is red.
    assert_eq!(chart.matches("fill:var(--tone-red)").count(), 1, "{chart}");
    let label_at = |name: &str| {
        let end = chart.find(&format!(">{name}</text>")).unwrap();
        let start = chart[..end].rfind("<text").unwrap();
        chart[start..end].to_owned()
    };
    assert_ne!(
        label_at("twin-a"),
        label_at("twin-b"),
        "coincident labels move apart"
    );
}

#[test]
fn a_chart_table_holds_its_numbers_with_numeric_columns_aligned() {
    let table = table(
        &["Family", "Core-hours", "Bugs caught"],
        &[
            vec!["oracle".to_owned(), charts::number(1659.6), "96".to_owned()],
            vec!["script".to_owned(), charts::number(8.27), "–".to_owned()],
        ],
    );
    assert!(table.contains("<summary>Table</summary>"));
    assert!(
        table.contains(
            "<tr><td>oracle</td><td class=\"c-num\">1,660</td><td class=\"c-num\">96</td></tr>"
        ),
        "{table}"
    );
    assert!(table.contains("<td class=\"c-num\">8.3</td><td class=\"c-num\">–</td>"));
    assert!(table.contains("<th>Family</th><th class=\"c-num\">Core-hours</th>"));
}
