//! The sources whose activated abilities a rule change is about.

use super::Named;
use crate::Zone;
use crate::filter::Filter;

#[cfg(doc)]
use super::Governed;

/// The sources whose activated abilities a [`Governed::ActivateAbilities`] or a
/// [`Governed::AbilityCosts`] is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AbilitySources {
    /// Those with a name, wherever they are, as "sources with the chosen name" says.
    Named(Named),
    /// The permanents a filter accepts, read for the controller of the permanent that makes
    /// the change, as "artifacts" in "Activated abilities of artifacts can't be activated."
    /// says. A filter that names a card type without "card", "spell" or "source" means only
    /// permanents ([CR 109.2](https://yawgatog.com/resources/magic-rules/#R1092)): "If a spell
    /// or ability uses a description of an object that includes a card type or subtype, but
    /// doesn't refer to a specific zone or include the word 'card,' 'spell,' 'source,' or
    /// 'scheme,' it means a permanent of that card type or subtype on the battlefield." So an
    /// artifact card's cycling in a hand is not stopped.
    Matching(Filter),
    /// The permanents a filter accepts, as [`AbilitySources::Matching`] says, but the one with
    /// the static ability: "other permanents you control".
    Others(Filter),
    /// The cards in the graveyard of the controller of the permanent that makes the change that a
    /// filter accepts, as "creature cards in your graveyard" says. It reaches no permanent, as
    /// [`AbilitySources::Matching`] reaches no card in a graveyard.
    GraveyardMatching(&'static Filter),
    /// Every card in a zone, whoever owns it, as "cards in graveyards" says. It reaches no
    /// permanent: [`AbilitySources::Matching`] stays battlefield-only, since a card type alone
    /// means a permanent (see CR 109.2).
    InZone(Zone),
    /// The permanent the Aura or Equipment with the ability is attached to, as "enchanted
    /// artifact" says.
    AttachedTo,
    /// The permanent chosen as the maker entered (see CR 607.2d). The restriction
    /// follows that object even if its controller changes (see CR 602.5).
    ChosenPermanent,
    /// Every source, wherever it is, as "Abilities you activate" says.
    Any,
    /// The power-up abilities of every source, and no other ability (see CR 702.193a), as
    /// "power-up abilities can't be activated" says. Only a [`Governed::ActivateAbilities`]
    /// ban with mana abilities says it.
    PowerUp,
}

impl AbilitySources {
    /// The sources in words, as a description of a game names them.
    pub(super) const fn words(self) -> &'static str {
        match self {
            AbilitySources::Named(_) => "sources with a chosen name",
            AbilitySources::Matching(_) => "some permanents",
            AbilitySources::Others(_) => "some other permanents",
            AbilitySources::GraveyardMatching(_) => "some cards in a graveyard",
            AbilitySources::InZone(_) => "the cards in a zone",
            AbilitySources::AttachedTo => "the permanent it is attached to",
            AbilitySources::ChosenPermanent => "the chosen permanent",
            AbilitySources::Any => "any source",
            AbilitySources::PowerUp => "power-up abilities",
        }
    }
}
