//! Choices several players make before anything is done with them, so that what follows
//! happens to all of them at once ([CR 101.4]): "If multiple players would make choices and/or
//! take actions at the same time, the active player (the player whose turn it is) makes any
//! choices required, then the next player in turn order (usually the player seated to the
//! active player's left) makes any choices required, followed by the remaining nonactive
//! players in turn order. Then the actions happen simultaneously."
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014

use super::{ChoiceEffect, Effect, Objects, Players};
use crate::prompt::Prompt;

/// What [`super::ChoiceEffect::Joint`] holds.
#[derive(Clone, Copy, Debug)]
pub enum JointChoice {
    /// "Each opponent may [action]. For each opponent who does, [reward]": each of `players`,
    /// starting with the next one after the controller, accepts or declines. Then each who
    /// accepted does `action`, in which they are "that player", and then `per_acceptance` is
    /// carried out once for each acceptance. "That many" counts them afterwards. Tempt with
    /// Discovery.
    OfferEach {
        players: Players,
        action: &'static Effect,
        per_acceptance: &'static Effect,
    },
    /// "Each player chooses a creature": every player in turn order picks one of `among`, in
    /// which they are "that player". The next instruction acts on every object picked, at once,
    /// as [`Objects::Those`]; one picked twice is acted on once. With `first`
    /// [`Players::EachPlayer`] the active player picks first, and with
    /// [`Players::EachOpponent`] the next player after the controller does. A player with
    /// nothing to pick is passed over. With `controllers_may`, "for each of them, its controller
    /// may": each player is offered those of `among` they control and picks any number, none
    /// included. Exhume; Disorienting Choice.
    CollectEach {
        first: Players,
        among: &'static Objects,
        prompt: Prompt,
        controllers_may: bool,
    },
    /// "Then each player who searched a library this way shuffles": the controller and everyone
    /// who accepted the offer before this, each once. The searches before it leave their
    /// libraries unshuffled ([`crate::Found::OntoBattlefieldWithoutShuffle`]). Tempt with
    /// Discovery.
    ShuffleSearchers,
    /// "Each player chooses a color, then exile colored permanents except those solely that
    /// controller's color": each player in turn order from the active player ([CR 101.4])
    /// announces a color, and then every permanent that has a color goes to exile at once,
    /// unless its one color is the one its controller chose. Selective Obliteration.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    KeepColorByController,
    /// "Collect one of two answers per opponent and run each branch for its group in order"
    /// ([`Effect::split_opponents`]). Seize the Spotlight.
    SplitOpponents {
        options: [&'static str; 2],
        first: &'static Effect,
        second: &'static Effect,
    },
    /// "Each player may draw up to `max` cards": every one of `players` says how many, in turn
    /// order, then all draw, and then each gains `drawn` life for each card they drew and
    /// `short` life for each card under `max` they didn't. A draw that was replaced drew no
    /// card (see CR 614.6). Temporary Truce; Kwain, Itinerant Meddler.
    DrawThenGain {
        players: Players,
        max: u8,
        drawn: u8,
        short: u8,
    },
}

impl Effect {
    /// "Each player chooses a color. Then exile each permanent unless it's colorless or it's only
    /// the color its controller chose." ([`JointChoice::KeepColorByController`]).
    pub const fn keep_color_by_controller() -> Effect {
        Effect::Choice(ChoiceEffect::Joint(JointChoice::KeepColorByController))
    }
}
