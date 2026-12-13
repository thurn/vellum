//! A ticket can leave its first machine before the repair lands.
use super::super::tests::release;
use super::*;

#[test]
fn a_reclaimed_ticket_credits_the_previous_workers_gate_without_counting_baseline_failures() {
    let mut conn = open();
    register(&mut conn);
    let ticket = file(&mut conn, &[("change", &[], &[])])[0].to_string();
    assert_eq!(
        post(&mut conn, "/claims", &claim(&ticket, "a"), at(1.0)).0,
        200
    );
    let mut body =
        json!({"machine":"m-1","ticket":ticket,"session":"a","failed":["unit:a","unit:b"]});
    for _ in 0..2 {
        assert_eq!(post(&mut conn, "/gate/failures", &body, at(2.0)).0, 200);
    }
    body["baseline"] = json!(["unit:b"]);
    assert_eq!(post(&mut conn, "/gate/failures", &body, at(3.0)).0, 200);
    assert_eq!(
        post(&mut conn, "/release", &release(&ticket, "a"), at(4.0)).0,
        200
    );
    assert_eq!(
        post(&mut conn, "/claims", &claim(&ticket, "b"), at(5.0)).0,
        200
    );
    assert_eq!(post(&mut conn, "/gate/failures", &body, at(6.0)).0, 409);
    let landing = landed(&ticket, "b", "repair");
    assert!(landing.get("gate_failures").is_none());
    assert_eq!(post(&mut conn, "/landed", &landing, at(7.0)).0, 200);
    let fixes = fix_outcomes::between(&conn, start(), at(8.0), None).unwrap();
    assert_eq!(fixes.len(), 1);
    assert_eq!(fixes[0].check.as_str(), "unit:a");
    assert_eq!(fixes[0].source, FixSource::Gate);
    assert_eq!(fixes[0].outcome, FixOutcome::Product);
}
