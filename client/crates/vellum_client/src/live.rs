//! Frame-thread operations (`tree`, `png`, and `do`) shared by the debug console and the console
//! socket (`console/socket.rs`).

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

use app_client::Client;
use kit_probe::agent::{TreeOptions, tree};
use vellum_host::Drive;
use vellum_render::Picture;

/// What a frame-thread request is answered with: the text after `ok`, or the reason for `error`.
pub type Answer = Result<String, String>;

/// Frame-thread state for `tree`, `png`, and `do` requests from either the debug console or the
/// console socket.
pub struct FrameOps {
    /// Where pictures are written: `live-<pid>-<n>.png`.
    out: PathBuf,
    pictures: u32,
    /// Scripts taken from the queue, to give to the frame loop (`Feed::scripts`).
    new_scripts: Vec<(u64, Drive)>,
    /// Each running script's id and the connection waiting for its end.
    scripts: Vec<(u64, Sender<Answer>)>,
    next_script: u64,
    trees: Vec<Sender<Answer>>,
    /// Pictures asked for and not yet drawn, then groups of askers waiting for one picture.
    pictures_asked: Vec<Sender<Answer>>,
    pictures_waiting: VecDeque<Vec<Sender<Answer>>>,
}

impl FrameOps {
    /// Creates a new `FrameOps` writing screenshots to `out`.
    #[must_use]
    pub fn new(out: PathBuf) -> Self {
        Self {
            out,
            pictures: 0,
            new_scripts: Vec::new(),
            scripts: Vec::new(),
            next_script: 0,
            trees: Vec::new(),
            pictures_asked: Vec::new(),
            pictures_waiting: VecDeque::new(),
        }
    }

    /// Queues a `tree` request to be answered on this frame.
    pub fn request_tree(&mut self, reply: Sender<Answer>) {
        self.trees.push(reply);
    }

    /// Queues a `png` request to be answered when the next frame is read back.
    pub fn request_png(&mut self, reply: Sender<Answer>) {
        self.pictures_asked.push(reply);
    }

    /// Queues a `do` drive script to start on the next tick.
    pub fn request_do(&mut self, script: Drive, reply: Sender<Answer>) {
        self.next_script += 1;
        self.new_scripts.push((self.next_script, script));
        self.scripts.push((self.next_script, reply));
    }

    /// The scripts to start on this tick.
    pub fn scripts(&mut self) -> Vec<(u64, Drive)> {
        std::mem::take(&mut self.new_scripts)
    }

    /// The script `id` ended, or stopped on an error.
    pub fn script_done(&mut self, id: u64, result: Result<(), String>) {
        if let Some(at) = self.scripts.iter().position(|(found, _)| *found == id) {
            let (_, reply) = self.scripts.remove(at);
            let _ = reply.send(result.map(|()| String::new()));
        }
    }

    /// Whether a picture of the frame just drawn is wanted. The askers so far share it.
    pub fn picture_wanted(&mut self) -> bool {
        if self.pictures_asked.is_empty() {
            return false;
        }
        self.pictures_waiting
            .push_back(std::mem::take(&mut self.pictures_asked));
        true
    }

    /// The picture of an earlier frame is ready: writes it and answers those who asked, on a
    /// thread of its own, since encoding a window-sized PNG takes longer than a frame.
    pub fn picture(&mut self, picture: Picture) {
        let Some(askers) = self.pictures_waiting.pop_front() else {
            return;
        };
        self.pictures += 1;
        let out = self.out.clone();
        let path = out.join(format!("live-{}-{}.png", std::process::id(), self.pictures));
        let written = std::thread::Builder::new()
            .name("live picture".to_owned())
            .spawn(move || {
                let written = std::fs::create_dir_all(&out)
                    .map_err(|error| format!("{}: {error}", out.display()))
                    .and_then(|()| picture.write_png(&path))
                    .map(|()| path.display().to_string());
                for asker in askers {
                    let _ = asker.send(written.clone());
                }
            });
        if let Err(error) = written {
            eprintln!("vellum: the live picture's thread did not start: {error}");
        }
    }

    /// Answers the `tree` requests with the client's frame at `clock`, after a first line that
    /// gives the clock as `just client tree`'s first line does (`t=1500ms`), so that a driver can
    /// time how long a prompt has been open on the app's own clock.
    pub fn trees(&mut self, client: &mut Client, clock: u64) {
        if self.trees.is_empty() {
            return;
        }
        client.prepare(clock);
        let printed = tree(client.frame(clock), &TreeOptions::default())
            .map(|printed| format!("t={}ms\n{printed}", clock / 1_000_000))
            .map_err(|error| error.to_string());
        for asker in self.trees.drain(..) {
            let _ = asker.send(printed.clone());
        }
    }
}
