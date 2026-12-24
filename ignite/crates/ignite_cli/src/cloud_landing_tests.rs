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
