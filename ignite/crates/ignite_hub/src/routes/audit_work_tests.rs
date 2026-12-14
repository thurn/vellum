use ignite_core::explore::AuditRequest;
use ignite_core::ids::TicketId;
use ignite_core::time::Timestamp;

use crate::auth::Writer;

fn ask(cloud: Option<&TicketId>, request: &AuditRequest) -> u16 {
    let mut conn = ignite_store::hub::open_in_memory().unwrap();
    let writer = Writer {
        machine: "cloud-worker".parse().unwrap(),
        actor: "test".to_owned(),
    };
    let body = serde_json::to_vec(request).unwrap();
    super::handle(&mut conn, &writer, cloud, &body, Timestamp::from_millis(0)).status
}

/// A cloud session can read the audit status, which shows whether a night's audit ran in
/// full, but cannot take persistent work or another ticket's nightly allowance. Before, the
/// status was refused with "this worker has no matching nightly ticket".
#[test]
fn a_cloud_session_reads_the_audit_status_but_takes_no_other_work() {
    let held = TicketId::new("AB123".to_owned()).unwrap();
    let other = TicketId::new("CD456".to_owned()).unwrap();
    assert_eq!(ask(Some(&held), &AuditRequest::Status), 200);
    assert_eq!(ask(None, &AuditRequest::Status), 200);
    assert_eq!(
        ask(Some(&held), &AuditRequest::Nightly { ticket: other }),
        403
    );
}
