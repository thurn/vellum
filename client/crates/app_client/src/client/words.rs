//! The client's one formatter, which turns the messages in the session's views into the text
//! the player reads. The client passes it, in `HudIn` and the features' inputs, to whatever
//! draws a message.

use game_table::words::Words;
use vellum_messages::Msg;

use super::Client;

impl Client {
    /// The formatter the client draws the views' messages with.
    #[must_use]
    pub fn words(&self) -> &Words {
        &self.words
    }

    /// Installs the app’s module sources, retaining them on locale changes.
    pub fn set_module_words(&mut self, sources: Vec<vellum_words::ModuleWords>) {
        self.module_words = sources;
        self.set_words(self.words.clone());
    }

    /// Replaces the client's formatter so subsequent frames draw messages in its locale.
    pub fn set_words(&mut self, words: Words) {
        let words = if self.module_words.is_empty() {
            words
        } else {
            words.with_modules(&self.module_words)
        };
        self.show.set_words(&words);
        // A chooser open now has options whose faces are written in the locale before.
        if let Some(view) = self.show.latest().map(|update| update.view.clone()) {
            self.show.faces_mut().sync_view(&view, &words);
        }
        self.words = words;
    }

    /// The text of each of `messages`, in order.
    pub(super) fn format_all(&self, messages: &[Msg]) -> Vec<String> {
        messages
            .iter()
            .map(|message| self.words.format(message))
            .collect()
    }
}
