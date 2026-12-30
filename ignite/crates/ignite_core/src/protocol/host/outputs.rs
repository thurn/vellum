//! The build outputs a verb process lends while a [`Run`](super::Run) of it waits for cores.

use serde::{Deserialize, Serialize};

/// What the verb process of a [`Run`] has done with the build outputs it can lend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outputs {
    /// It holds them, so the command may start.
    Held,
    /// It has lent them.
    Lent,
    /// Another command uses them, or this one is no longer wanted: the daemon gives the cores
    /// back and forgets the request. A later call with the same request ID queues it again.
    Busy,
}

#[cfg(test)]
mod tests {
    use super::super::RunReply;
    use super::Outputs;

    /// The two sides of this can be of different releases, so the words on the wire are fixed.
    #[test]
    fn the_words_for_lent_outputs_are_fixed() {
        let words = [Outputs::Held, Outputs::Lent, Outputs::Busy].map(|outputs| {
            let word = serde_json::to_value(outputs).unwrap();
            assert_eq!(
                serde_json::from_value::<Outputs>(word.clone()).unwrap(),
                outputs
            );
            word
        });
        assert_eq!(words, ["held", "lent", "busy"]);
        let what = "8 cores".to_owned();
        let replies = [
            (
                RunReply::Lend { what },
                r#"{"state":"lend","for":"8 cores"}"#,
            ),
            (RunReply::Granted, r#"{"state":"granted"}"#),
        ];
        for (reply, text) in replies {
            assert_eq!(serde_json::to_string(&reply).unwrap(), text);
            assert_eq!(serde_json::from_str::<RunReply>(text).unwrap(), reply);
        }
    }
}
