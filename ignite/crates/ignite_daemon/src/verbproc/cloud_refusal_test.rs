use super::*;
use std::sync::mpsc;

#[test]
fn a_cloud_landing_publishes_its_refusal_while_progress_is_blocked() {
    let scratch = Scratch::new("cloud-refusal");
    let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
    let handles = Handles::open(Arc::new(FakeClock::new(T0)), db.clone()).unwrap();
    let request = Request {
        verb: "land".to_owned(),
        ..request()
    };
    let handle = handles.create_for("land", None, None, Some(&request));
    let host = Arc::new(FakeHost::default());
    let (entered, release) = host.pause_next_step();
    let entered = Mutex::new(entered);
    let process = Process {
        cloud_gate: true,
        ..process(&scratch, &db, &handle, &host)
    };
    let (finished, outcome) = mpsc::channel();

    std::thread::scope(|scope| {
        scope.spawn(move || {
            let reply = process.run(|remote, _, _| {
                Ok(assembled(
                    remote,
                    FakeVerb(Box::new(move |_| {
                        lock(&entered).recv().unwrap();
                        Reply::text(Exit::CheckFailed, "gate refused")
                    })),
                ))
            });
            finished.send(reply).unwrap();
        });
        let received = outcome.recv_timeout(Duration::from_secs(10));
        let row = handle_store::ending(&lock(&db), handle.as_str()).unwrap();
        release.send(()).unwrap();
        assert_eq!(
            reply_of(received.expect("the progress call blocked the refusal")).exit,
            Exit::CheckFailed
        );
        assert_eq!(row.unwrap().1, i64::from(Exit::CheckFailed.code()));
    });
}
