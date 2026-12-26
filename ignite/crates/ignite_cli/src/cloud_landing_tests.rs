use ignite_core::time::Timestamp;
use ignite_store::local::rows;

use super::*;

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let home = ignite_core::test_files::temp_dir().join(format!("cloud-landing-{name}"));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        Home(home)
    }

    /// Records the landing `id`, which ended with `exit`, or runs when that is `None`.
    fn landing(&self, id: &str, exit: Option<i64>) {
        let conn = ignite_store::local::open(&self.0.join("daemon.db")).unwrap();
        let now = SystemClock.now().to_string();
        let row = rows::Handle {
            id: id.to_owned(),
            verb: "land".to_owned(),
            session: None,
            tree: None,
            state: if exit.is_some() { "done" } else { "running" }.to_owned(),
            exit,
            reply: None,
            started_at: now.clone(),
            finished_at: exit.is_some().then_some(now),
            pid: None,
            executable: None,
            protocol: None,
        };
        handles::upsert(&conn, &row).unwrap();
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_landing_whose_process_lives_is_joined_and_one_whose_process_died_is_not() {
    let home = Home::new("runs");
    assert_eq!(to_join(&home.0), None, "nothing has run here");
    home.landing("L-4", None);
    assert_eq!(to_join(&home.0), None, "its process is gone");
    let handle = Handle::new("L-4").unwrap();
    let process = ignite_daemon::verbproc::hold(&home.0, &handle).unwrap();
    assert!(process.is_some());
    assert_eq!(to_join(&home.0), Some(Joined::Running(handle)));
}

#[test]
fn only_a_landing_that_landed_unseen_answers_the_next_command() {
    let home = Home::new("unseen");
    std::fs::write(home.0.join(WAITING), Timestamp::EPOCH.to_string()).unwrap();
    home.landing("L-5", Some(2));
    assert_eq!(to_join(&home.0), None, "a refused landing is tried again");
    home.landing("L-6", Some(0));
    let landed = Joined::Landed(Handle::new("L-6").unwrap());
    assert_eq!(to_join(&home.0), Some(landed));
    // A command that waited and got the result leaves nothing to answer with.
    Waiting::begin(&home.0).answered();
    assert_eq!(to_join(&home.0), None);
}

/// A landing asks the hub about an emergency just before it pushes. A hub that is busy then has
/// changed nothing, so the landing asks again and goes on.
#[test]
fn a_busy_hub_does_not_end_a_landing() {
    use ignite_core::protocol::cloud::CloudSessionFile;
    use ignite_core::traits::Hub as _;

    let busy = r#"{"error":"the hub's database is busy","retryable":true}"#;
    let answers = [(503, busy), (503, busy), (200, r#"{"emergency":null}"#)];
    let session = CloudSessionFile {
        listener: answers_in_turn(answers),
        tokens: serde_json::from_value(serde_json::json!({
            "session": "cse_01AbCdEfGhIjKlMnOpQrStUv", "ticket": "T1", "machine": "cloud-cse_01AbCdEfGhIjKlMnOpQrStUv",
            "work_token": "w", "work_expires_at": "2026-12-02T00:00:00Z",
            "report_token": "r", "report_expires_at": "2026-12-02T00:00:00Z",
        }))
        .unwrap(),
        transcript: None,
    };
    let mut hub = ignite_daemon::cloud_hub::CloudHub::new(session);
    hub.retry_pause = std::time::Duration::ZERO;
    assert_eq!(hub.emergency_in_force().unwrap(), None);
}

/// A server that answers one request with each of `answers` in turn.
fn answers_in_turn<const N: usize>(answers: [(u16, &'static str); N]) -> String {
    use std::io::{BufRead as _, Read as _, Write as _};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for (stream, (status, reply)) in listener.incoming().zip(answers) {
            let mut reader = std::io::BufReader::new(stream.unwrap());
            let mut length = 0;
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap() > 2 {
                if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                line.clear();
            }
            reader.read_exact(&mut vec![0; length]).unwrap();
            write!(
                reader.get_mut(),
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .unwrap();
        }
    });
    format!("http://127.0.0.1:{port}")
}
