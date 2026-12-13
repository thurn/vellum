use super::*;

#[test]
fn batch_matches_the_ticket_service_json() {
    let batch: BatchRequest = serde_json::from_str(
        r#"{"if": [{"id": "a.1", "version": 7}, {"seq": 9}, {"id": "a.1", "status": "open"}],
            "ops": [
              {"op": "create", "fields": {"title": "Split", "priority": 2}, "parent": "a",
               "deps": [{"on": "a.1"}]},
              {"op": "dep_add", "id": "$0", "on": "a.2", "kind": "waits-for"},
              {"op": "close", "id": "a.1", "reason": "done"}
            ]}"#,
    )
    .unwrap();
    assert_eq!(
        batch.preconditions[0],
        Precondition::Version {
            id: "a.1".parse().unwrap(),
            version: Seq(7)
        }
    );
    assert_eq!(batch.preconditions[1], Precondition::Seq { seq: Seq(9) });
    assert!(matches!(
        batch.preconditions[2],
        Precondition::Status { .. }
    ));
    assert!(matches!(
        &batch.ops[1],
        Operation::DepAdd {
            kind: Some(EdgeKind::WaitsFor),
            ..
        }
    ));
    let text = serde_json::to_string(&batch.ops[2]).unwrap();
    assert!(text.contains(r#""op":"close""#), "{text}");
}

#[test]
fn lease_ops_are_tagged_by_op() {
    let op: LeaseOp =
        serde_json::from_str(r#"{"op": "acquire", "holder": "s1", "ttl_s": 60}"#).unwrap();
    assert!(matches!(
        op,
        LeaseOp::Acquire {
            no_queue: false,
            ..
        }
    ));
}

#[test]
fn update_fields_distinguish_absent_from_null() {
    let fields: TicketFields = serde_json::from_str(r#"{"assignee": null, "title": "x"}"#).unwrap();
    assert_eq!(fields.assignee, Some(None));
    assert_eq!(fields.parent, None);
    let back = serde_json::to_value(&fields).unwrap();
    assert_eq!(back, serde_json::json!({"title": "x", "assignee": null}));
}
