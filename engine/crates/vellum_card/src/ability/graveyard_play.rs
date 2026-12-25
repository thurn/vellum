//! A permanent's permission to play one card from its controller's graveyard each turn, a land or
//! a spell ([`Ability::play_from_graveyard_each_turn`]).

use super::{Ability, AbilityKind, OfKind};
use crate::continuous::Modification;
use crate::filter::Filter;

/// What [`Ability::play_from_graveyard_each_turn`] allows, and what it says of the card played.
#[derive(Clone, Copy, Debug)]
pub struct GraveyardPlay {
    /// The spells it lets its controller cast. It lets them play any land.
    pub spells: Filter,
    /// "If you do, it gains [abilities]": abilities among the face's grants
    /// ([`Modification::Grant`]). A spell has them as the permanent it becomes too
    /// ([CR 400.7a]): "Effects from spells, activated abilities, and triggered abilities that
    /// change the characteristics or controller of a permanent spell on the stack continue to
    /// apply to the permanent that spell becomes."
    ///
    /// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
    pub changed: &'static [Modification],
}

impl Ability {
    /// "Once during each of your turns, you may play a land from your graveyard or cast a [spell
    /// `spells` accepts] from your graveyard. If you do, it gains [abilities]." A static ability
    /// of a permanent: as [`Ability::cast_from_graveyard_each_turn`], but playing a land uses the
    /// same permission as casting a spell does, so its controller does one of the two each turn
    /// for each permanent with the ability. A land played this way uses a land play. Serra
    /// Paragon.
    pub const fn play_from_graveyard_each_turn(play: &'static GraveyardPlay) -> Ability {
        Ability {
            of_kind: OfKind::PlayFromGraveyard(play),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The terms of [`Ability::play_from_graveyard_each_turn`], if this is one.
    pub const fn graveyard_play(&self) -> Option<&'static GraveyardPlay> {
        if let OfKind::PlayFromGraveyard(play) = self.of_kind {
            Some(play)
        } else {
            None
        }
    }
}
