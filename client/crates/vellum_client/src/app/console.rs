//! Frame-thread console command dispatch (`ui reset`, `update check`, `tree`, `png`, `do`, `report`, and
//! tools-only `fixture` and `playground`) and non-blocking reply draining.

use app_client::{Client, Input};
#[cfg(feature = "tools")]
use vellum_session::protocol::Side;

use super::{AppFeed, FrameLog, Source};
use crate::console::ConsoleService;
#[cfg(feature = "tools")]
use crate::fixture::Fixture;

impl AppFeed {
    /// Delivers any completed `ConsoleService` replies and async `console_ops` (`png`, `do`)
    /// replies without blocking the frame thread.
    pub(super) fn drain_console_replies(&mut self, client: &mut Client) {
        let mut idx = 0;
        while idx < self.pending_console_ops.len() {
            match self.pending_console_ops[idx].0.try_recv() {
                Ok(answer) => {
                    let (_, reply_tx) = self.pending_console_ops.swap_remove(idx);
                    let reply = match answer {
                        Ok(text) if text.is_empty() => vellum_console::Reply::ok_text("ok"),
                        Ok(text) => vellum_console::Reply::ok_text(text),
                        Err(err) => vellum_console::Reply::err(err),
                    };
                    let _ = reply_tx.send(reply);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => idx += 1,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    let (_, reply_tx) = self.pending_console_ops.swap_remove(idx);
                    let _ = reply_tx.send(vellum_console::Reply::err(
                        "client frame thread closed before answering",
                    ));
                }
            }
        }
        let mut idx = 0;
        while idx < self.pending_console.len() {
            match self.pending_console[idx].try_recv() {
                Ok(reply) => {
                    self.pending_console.swap_remove(idx);
                    client.handle(Input::ConsoleReply(reply));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => idx += 1,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.pending_console.swap_remove(idx);
                }
            }
        }
    }

    /// Executes a `Scope::Client` command (or `report` with a live frame) on the frame thread.
    pub(super) fn handle_console_client_command(
        &mut self,
        client: &mut Client,
        clock: u64,
        cmd: crate::console::ClientCommand,
    ) {
        match cmd.command.name {
            "ui reset" => {
                client.reset_ui();
                let _ = cmd.reply.send(vellum_console::Reply::ok_text("UI reset"));
            }
            "reopen-seat" => {
                let seat = match cmd.command.args.first() {
                    Some(&vellum_console::ParsedArg::Int(seat)) => u8::try_from(seat).ok(),
                    _ => None,
                };
                let reply = match seat {
                    Some(seat) => {
                        client.reopen_seat(seat);
                        vellum_console::Reply::ok_text(format!("opening seat {seat}"))
                    }
                    None => vellum_console::Reply::err("usage: reopen-seat <seat>"),
                };
                let _ = cmd.reply.send(reply);
            }
            "update check" => {
                let reply = match &self.swap {
                    Some(swap) => {
                        swap.check_now();
                        vellum_console::Reply::ok_text("checking for updates")
                    }
                    None => vellum_console::Reply::err("this build has no updater"),
                };
                let _ = cmd.reply.send(reply);
            }
            "tree" => {
                let (tx, rx) = std::sync::mpsc::channel();
                self.console_ops.request_tree(tx);
                self.console_ops.trees(client, clock);
                let reply = match rx.try_recv() {
                    Ok(Ok(text)) => vellum_console::Reply::ok_text(text),
                    Ok(Err(err)) => vellum_console::Reply::err(err),
                    Err(_) => vellum_console::Reply::err("could not read UI tree"),
                };
                let _ = cmd.reply.send(reply);
            }
            "png" => {
                let (tx, rx) = std::sync::mpsc::channel();
                self.console_ops.request_png(tx);
                self.pending_console_ops.push((rx, cmd.reply));
            }
            "do" => {
                let action = match cmd.command.args.first() {
                    Some(vellum_console::ParsedArg::Text(s)) => s.trim(),
                    _ => "",
                };
                match vellum_host::Drive::parse("console", action) {
                    Ok(script) => {
                        let (tx, rx) = std::sync::mpsc::channel();
                        self.console_ops.request_do(script, tx);
                        self.pending_console_ops.push((rx, cmd.reply));
                    }
                    Err(err) => {
                        let _ = cmd.reply.send(vellum_console::Reply::err(err));
                    }
                }
            }
            "report" => {
                let reply = self.run_console_report(client, &cmd.command);
                let _ = cmd.reply.send(reply);
            }
            #[cfg(feature = "tools")]
            "fixture" => {
                let reply = self.run_console_fixture(&cmd.command);
                let _ = cmd.reply.send(reply);
            }
            #[cfg(feature = "tools")]
            "playground" => {
                let reply = self.run_console_playground(&cmd.command);
                let _ = cmd.reply.send(reply);
            }
            _ => {
                let _ = cmd.reply.send(vellum_console::Reply::not_implemented());
            }
        }
    }

    fn run_console_report(
        &mut self,
        client: &Client,
        command: &vellum_console::ParsedCommand,
    ) -> vellum_console::Reply {
        let description = match command.args.first() {
            Some(vellum_console::ParsedArg::Text(s)) => s.clone(),
            _ => String::new(),
        };
        let transcript = self
            .console
            .as_ref()
            .map_or_else(String::new, ConsoleService::transcript_text);
        let frame_log = self
            .log
            .borrow_mut()
            .as_mut()
            .and_then(|result| result.as_mut().ok())
            .map(FrameLog::bug_attachment);
        let live = match &self.source {
            Some(Source::Live(commands)) => Some(commands),
            _ => None,
        };
        match self
            .bugs
            .save_console_report(description, transcript, client, frame_log, live)
        {
            Ok(folder) => {
                vellum_console::Reply::ok_text(format!("bug report saved in {}", folder.display()))
            }
            Err(err) => vellum_console::Reply::err(err),
        }
    }

    #[cfg(feature = "tools")]
    fn run_console_fixture(
        &mut self,
        command: &vellum_console::ParsedCommand,
    ) -> vellum_console::Reply {
        let name = match command.args.first() {
            Some(vellum_console::ParsedArg::Text(s)) => s.as_str(),
            _ => "",
        };
        match Fixture::new(name, Side::YOU) {
            Ok(fixture) => {
                self.source = Some(Source::Fixture(Box::new(fixture)));
                self.ended = false;
                vellum_console::Reply::ok_text(format!("loaded fixture '{name}'"))
            }
            Err(err) => vellum_console::Reply::err(err),
        }
    }

    #[cfg(feature = "tools")]
    fn run_console_playground(
        &mut self,
        command: &vellum_console::ParsedCommand,
    ) -> vellum_console::Reply {
        let card = match command.args.first() {
            Some(vellum_console::ParsedArg::Card(s) | vellum_console::ParsedArg::Text(s)) => {
                s.as_str()
            }
            _ => "",
        };
        let Some(card_name) = crate::playground::find(card) else {
            return vellum_console::Reply::err(format!("no playground card matching '{card}'"));
        };
        let loaded = match crate::playground::examples(&card_name) {
            Ok(loaded) => loaded,
            Err(err) => return vellum_console::Reply::err(err),
        };
        let Some(first) = loaded.examples.first() else {
            return vellum_console::Reply::err(format!(
                "card '{card_name}' has no playground examples"
            ));
        };
        let Some(Source::Live(commands)) = &mut self.source else {
            return vellum_console::Reply::err("no live session to start playground");
        };
        commands.send(app_client::command::SessionCommand::PlaygroundStart {
            card: card_name.clone(),
            variant: first.name.clone(),
        });
        vellum_console::Reply::ok_text(format!(
            "started playground '{}' ({})",
            card_name, first.name
        ))
    }
}
