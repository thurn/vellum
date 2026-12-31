//! Choices several players make before anything is done with them, so that what follows
//! happens to all of them at once ([CR 101.4]): "If multiple players would make choices and/or
//! take actions at the same time, the active player (the player whose turn it is) makes any
//! choices required, then the next player in turn order (usually the player seated to the
//! active player's left) makes any choices required, followed by the remaining nonactive
//! players in turn order. Then the actions happen simultaneously."
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014

use super::{ChoiceEffect, Effect, Objects, Players};
use crate::CounterKind;
use crate::filter::Filter;
use crate::index::AbilityIx;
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
    /// [`Players::EachOpponent`] the next player after the controller does, and with
    /// [`Players::You`] the controller does ("starting with you"). A player with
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
    /// "Draw a card, then each other player may draw a card. Whenever a card is drawn this way,
    /// [reflexive ability]": the controller draws a card, then every one of `players` says in turn
    /// order whether they will, and then those who said so draw. The reflexive ability at `then`
    /// of the same face triggers once for each card that anyone drew ([CR 603.12a]): "if the trigger
    /// event or events occur multiple times during the resolution of the spell or ability that
    /// created it, the reflexive triggered ability will trigger once for each of those times." A
    /// draw that was replaced by something else drew no card, and one replaced by two draws drew
    /// two (see CR 614.6). Explosion of Riches.
    ///
    /// [CR 603.12a]: https://yawgatog.com/resources/magic-rules/#R60312a
    DrawThenOffer { players: Players, then: AbilityIx },
    /// "For each opponent, tap up to one untapped creature you control. When you do, [reflexive
    /// ability]": for each of `players` in turn order, the controller picks up to one untapped
    /// permanent that `among` accepts and that they did not pick for a player before. These are no
    /// targets. Then all of them become tapped at once, and the reflexive ability at `then` of the
    /// same face triggers once for each that did ([CR 603.12a]): "if the trigger event or events
    /// occur multiple times during the resolution of the spell or ability that created it, the
    /// reflexive triggered ability will trigger once for each of those times." In each of those
    /// abilities [`Players::ThatPlayer`] is the player the permanent was picked for, and
    /// [`Objects::Carried`] is that permanent. Nihiloor.
    ///
    /// [CR 603.12a]: https://yawgatog.com/resources/magic-rules/#R60312a
    TapOneForEach {
        players: Players,
        among: Filter,
        then: AbilityIx,
    },
    /// "Choose a player. [They do something.] Choose a second player to [do something]. Then choose
    /// a third player to [do something]": the controller chooses a player for each instruction as
    /// it is reached ([CR 608.2d]), never one chosen before, and that player is
    /// [`Players::ThatPlayer`] in it. The instructions left once nobody is left to choose are not
    /// carried out. Gluntch, the Bestower.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    DistinctPlayers(&'static [Effect]),
    /// "Choose a [creature] you control, then each opponent chooses a [creature] they control with
    /// equal or lesser power": the controller must choose one of `among` if they control one, and
    /// then each opponent in turn order who controls one with no more power chooses one. The
    /// outcome is every permanent chosen, and nothing where the controller chose none. Sculpted
    /// Sunburst.
    NoStrongerThanYours(Filter),
    /// "They choose a [creature] they control, then you choose a [creature] you control": `first` and
    /// then `then` each choose one permanent of their own that `among` accepts ([CR 608.2d]), in the
    /// order printed and not in turn order, each knowing the choices before. One who has none
    /// chooses nothing, and the other still chooses. The outcome is every permanent chosen. Tunnel of
    /// Love.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    OwnThenOwn {
        first: Players,
        then: Players,
        among: Filter,
    },
    /// [`ChoiceEffect::BalanceToFewest`] with the last two steps the other way round: lands, then
    /// cards in hand, then creatures. "Players discard cards and sacrifice creatures the same way."
    /// Magus of the Balance.
    BalanceDiscardingFirst,
    /// "[Player] chooses a [permanent] and puts [count] [kind] counters on it": each of `players`
    /// in turn order chooses one of `among` ([CR 608.2d]), only one that they control with `own`,
    /// and then all the counters are put at once ([CR 101.4]), so a permanent that several players
    /// chose gets `count` from each. Each player puts their own, not the controller, which matters
    /// to an effect such as Vorinclex, Monstrous Raider's. A player with nothing to choose puts
    /// none. The outcome is the permanents chosen. Gluntch, the Bestower; Eye of Doom.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    CountersOnChosen {
        players: Players,
        among: Filter,
        prompt: Prompt,
        own: bool,
        kind: CounterKind,
        count: u8,
    },
}

impl Effect {
    /// "Each player chooses a color. Then exile each permanent unless it's colorless or it's only
    /// the color its controller chose." ([`JointChoice::KeepColorByController`]).
    pub const fn keep_color_by_controller() -> Effect {
        Effect::Choice(ChoiceEffect::Joint(JointChoice::KeepColorByController))
    }
}
