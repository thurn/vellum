//! How the client mounts the bug report: what its window reads, and what its requests to open,
//! close, freeze the frame and save the report do.

use app_screens::screens::Sheet;
use app_screens::screens::bug_report::{self, BugReport};
use kit_ui::element::Element;
use kit_ui::widgets::FieldState;

use super::{Features, Mounted, ViewInputs, update};
use crate::client::Client;
use crate::command::Request;

impl Client {
    pub(in crate::client) fn update_bug(&mut self, message: &bug_report::Message) -> bool {
        update::<BugReport>(self, message)
    }
}

impl Mounted for BugReport {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let slot = features.slot::<Self>();
        if matches!(slot.state().stage, bug_report::BugStage::Capturing { .. }) {
            return None;
        }
        Some(slot.view(bug_report::Inputs {
            window: inputs.window,
            words: inputs.hud.words.clone(),
            layout: bug_report::Layout::new(inputs.profile),
            description: inputs.fields.get(bug_report::DESCRIPTION),
        }))
    }

    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        match request {
            bug_report::Request::Open => return client.change_sheet(Some(Sheet::BugReport)),
            bug_report::Request::Close => return client.change_sheet(None),
            bug_report::Request::FreezeFrame => {
                client
                    .layer
                    .set_field(bug_report::DESCRIPTION, FieldState::default());
                client.requests.push_back(Request::FreezeFrame);
            }
            bug_report::Request::FocusDescription => {
                client.features.focus_after_show = Some(bug_report::DESCRIPTION);
            }
            bug_report::Request::ClearFocus => client.layer.focus(None),
            bug_report::Request::Save {
                description,
                ai,
                region,
                window,
            } => {
                client.requests.push_back(Request::SaveBug {
                    description,
                    ai,
                    region,
                    window,
                });
            }
        }
        false
    }
}
