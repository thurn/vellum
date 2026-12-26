//! The cards whose owner a finished game for ante changed.

use serde::{Deserialize, Serialize};

use super::Side;

/// A card whose owner the game changed
/// ([CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072): "At the end of the game,
/// the winner becomes the owner of all the cards in the ante zone").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferView {
    /// The card's name.
    pub name: String,
    /// Who owned it as the game began, or who brought it into the game.
    pub from: Side,
    /// Who owns it now.
    pub to: Side,
}
