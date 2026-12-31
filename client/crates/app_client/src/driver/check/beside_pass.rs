//! "Beside pass": the buttons of a priority end it. A payment or other action of the priority
//! belongs to the card or life total it happens on, so none stands with Pass as a button.

use super::{Context, Fault, Page, Rule, Subject};
use kit_probe::agent::tree::locator_of;
use kit_scene::hit::bounds;

impl Page {
    /// Adds a fault for each button of an open priority that answers with an option, and
    /// returns how many of the priority's drawn buttons it looked at.
    pub(super) fn check_beside_pass(&self, context: &Context, faults: &mut Vec<Fault>) -> usize {
        let frame = self.client.last_frame();
        let mut judged = 0;
        for (id, option) in self.client.priority_buttons() {
            let Some(index) = (0..).zip(&frame.resolved).find(|(_, e)| e.id == id) else {
                continue;
            };
            judged += 1;
            if !option {
                continue;
            }
            let element = Subject {
                locator: locator_of(frame, index.0),
                rect: bounds(index.1),
            };
            faults.push(Fault {
                rule: Rule::BesidePass,
                message: format!(
                    "{} answers a priority with an option beside Pass",
                    element.describe()
                ),
                elements: vec![element],
                at: context.at,
            });
        }
        judged
    }
}
