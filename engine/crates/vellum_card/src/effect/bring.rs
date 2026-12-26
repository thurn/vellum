//! What [`Effect::Bring`](super::Effect::Bring) holds: the instructions that bring objects or
//! tokens from one place to another in steps of their own.

use super::operands::Operands;
use super::{Arrival, Effect, Objects, Players, SizedTokens};
use crate::filter::Filter;

/// A multi-step instruction that moves cards or makes tokens.
#[derive(Clone, Copy, Debug)]
pub enum Bring {
    /// "Search your library, graveyard, and/or outside the game for [a card `filter` accepts]
    /// you own, reveal it, and put it into your hand. If you search your library this way,
    /// shuffle." A card outside the game is in the sideboard
    /// ([CR 400.11b](https://yawgatog.com/resources/magic-rules/#R40011b)). Invasion of Arcavios.
    SearchZonesOrOutside { filter: Filter },
    /// "Exile cards from the top of your library until you exile `matches` [cards `filter`
    /// accepts]. You may cast one of them without paying its mana cost. Put one of them into
    /// your hand. Then put the other cards exiled this way on the bottom of your library in a
    /// random order." `cast` offers the cast and names the matching cards as
    /// [`Objects::Those`](super::Objects::Those). Invasion of Alara.
    ExileUntilCastOne {
        player: Players,
        filter: Filter,
        matches: u8,
        cast: &'static Effect,
    },
    /// [`Effect::CreateSizedTokens`] whose tokens arrive as `arrival` says: "create a tapped and
    /// attacking X/X green Dinosaur creature token". Ghalta and Mavren.
    SizedTokensArriving(&'static SizedTokens, &'static Arrival),
    /// "Exile [objects] until [anchor] leaves the battlefield", for an anchor other than the
    /// ability's source ([`super::build::exile_until_leaves`]).
    ExileUntilLeaves { objects: Objects, anchor: Objects },
}

impl Bring {
    /// The players, objects, amounts and filter the instruction reads.
    pub(super) const fn operands(&self) -> Operands<'_> {
        match self {
            Bring::SearchZonesOrOutside { filter } => {
                Operands::of_players(&Players::You).filter(Some(filter))
            }
            Bring::ExileUntilCastOne { player, filter, .. } => {
                Operands::of_players(player).filter(Some(filter))
            }
            Bring::SizedTokensArriving(sized, _) => Operands {
                size: Some(&sized.size),
                ..Operands::of_players(&sized.player).amount(&sized.count)
            },
            Bring::ExileUntilLeaves { objects, anchor } => Operands {
                to: Some(anchor),
                ..Operands::of_objects(objects)
            },
        }
    }
}
