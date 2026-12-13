use serde_json::{Value, json};

use super::{TestHub, list_check, new_result, record};

#[test]
fn a_local_test_never_inherits_its_batch_wall_time() {
    let hub = TestHub::start("batch-prices");
    let mut local = record(588.574_766_766, &Value::Null);
    local["cpu_s"] = json!(934.873_744);
    let ids = hub.post(
        "/records",
        &json!({"records":[local,record(120.0,&Value::Null)]}),
    );
    let local = ids["ids"][0].as_u64().unwrap();
    let guest = ids["ids"][1].as_u64().unwrap();
    hub.conn
        .lock()
        .unwrap()
        .execute(
            "INSERT INTO compile_units (record,crate_name,mode,cpu_s,rebuilt)
         VALUES (?1,'pkg::all','run',0.01,0)",
            [i64::try_from(local).unwrap()],
        )
        .unwrap();
    let cases = [
        (
            "pkg::all::tiny",
            local,
            json!({"cpu_ms":0,"shared_by":0}),
            0.000_5,
        ),
        ("fast", local, json!({"cpu_ms":1,"shared_by":0}), 0.001),
        (
            "sub",
            local,
            json!({"cpu_ms":0,"test_cpu_ns":275_000}),
            0.000_275,
        ),
        ("zero", local, json!({"test_cpu_ns":0}), 0.0),
        (
            "guest",
            guest,
            json!({"cpu_ms":20,"wall_ms":10000,"shared_by":12}),
            10.0,
        ),
        ("legacy", guest, json!({"cpu_ms":30}), 120.0),
        ("old", local, json!({}), 934.873_744),
        ("other::all::tiny", local, json!({}), 934.873_744),
        (
            "other::all::missing",
            0,
            json!({"cpu_ms":1234,"wall_ms":980,"shared_by":1}),
            1.234,
        ),
        ("pkg::all::guest", guest, json!({"cpu_ms":0}), 120.0),
        (
            "count",
            local,
            json!({"cpu_ms":2,"instructions":1_000_000_000}),
            1.0,
        ),
    ];
    let mut rows = Vec::new();
    for (index, (name, id, cost, _)) in cases.iter().enumerate() {
        let check = format!("rust:{name}");
        list_check(&hub, &check, "rust");
        let mut result = new_result(&check, index, "pass", *id);
        result["cost"] = cost.clone();
        rows.push(result);
    }
    hub.post("/results/store", &json!({"results":rows}));
    let (status, reply) = hub.send("GET", "/checks/stats?family=rust", None, false);
    assert_eq!(status, 200);
    for (name, _, _, expected) in cases {
        let row = reply["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["check"] == format!("rust:{name}"))
            .unwrap();
        assert!(
            (row["median_cost"].as_f64().unwrap() - expected).abs() < 1e-9,
            "{row}"
        );
    }
}
