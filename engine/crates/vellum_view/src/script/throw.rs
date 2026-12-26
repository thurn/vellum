//! A card thrown onto a mat of permanents.

use super::Act;
use super::build::Builder;
use crate::prompt::Thrown;

impl Builder<'_> {
    /// Each throw since the seat's latest view, in a beat of its own. It comes before the
    /// view's events: the seat's latest view was of the question that the throw answered, so
    /// everything it was not told of yet happened after the card left the player's hand. The
    /// seat was already told of the first `told` throws of the game.
    pub(super) fn throw(&mut self, throws: &[Thrown], told: u32) {
        for thrown in throws.iter().filter(|thrown| thrown.number > told) {
            let Some(object) = self.table.objects.get(&thrown.object).cloned() else {
                continue;
            };
            self.open = false;
            self.emit(
                Act::Throw {
                    object,
                    mat: thrown.mat.clone(),
                    release: thrown.release,
                },
                thrown.cause,
            );
            self.open = false;
        }
    }
}
