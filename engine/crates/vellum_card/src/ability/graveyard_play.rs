//! A permanent's permission to play one card from its controller's graveyard each turn, a land or
//! a spell ([`Ability::play_from_graveyard_each_turn`]).

use super::{Ability, AbilityKind, OfKind};
use crate::continuous::Modification;
use crate::filter::Filter;

/// What [`Ability::play_from_graveyard_each_turn`] allows, and what it says of the card played.
#[derive(Clone, Copy, Debug)]
pub struct GraveyardPlay {
    /// The spells it lets its controller cast. It lets them play any land, unless the ability says
    /// which ([`Ability::play_matching_from_graveyard_each_turn`]).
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

/// What [`Ability::play_matching_from_graveyard_each_turn`] allows: a [`GraveyardPlay`] for only
/// some lands.
#[derive(Clone, Copy, Debug)]
pub struct GraveyardLandPlay {
    pub play: GraveyardPlay,
    /// The lands it lets its controller play, read of the land card in the graveyard.
    pub lands: Filter,
}

/// Which lands an [`OfKind::PlayFromGraveyard`] lets its controller play, and from where it lets them
/// play a card.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PlayedFrom {
    /// Any land, and a graveyard alone.
    Graveyard(&'static GraveyardPlay),
    /// Some lands, and a graveyard alone.
    GraveyardLands(&'static GraveyardLandPlay),
    /// Any land, from a graveyard or outside the game.
    GraveyardOrOutside(&'static GraveyardPlay),
}

impl PlayedFrom {
    /// The spells it accepts, and what it says of the card played.
    pub(crate) const fn play(self) -> &'static GraveyardPlay {
        match self {
            PlayedFrom::Graveyard(play) | PlayedFrom::GraveyardOrOutside(play) => play,
            PlayedFrom::GraveyardLands(of) => &of.play,
        }
    }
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
            of_kind: OfKind::PlayFromGraveyard(PlayedFrom::Graveyard(play)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "Once during each of your turns, you may play a [land] or cast a [spell] from your graveyard. If you do, it gains [abilities].": as
    /// [`Ability::play_from_graveyard_each_turn`], but only for some lands, as "historic land" says.
    /// The Eighth Doctor.
    pub const fn play_matching_from_graveyard_each_turn(
        play: &'static GraveyardLandPlay,
    ) -> Ability {
        Ability {
            of_kind: OfKind::PlayFromGraveyard(PlayedFrom::GraveyardLands(play)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The lands that [`Ability::play_matching_from_graveyard_each_turn`] is for, if this is one.
    pub const fn graveyard_play_lands(&self) -> Option<&'static Filter> {
        if let OfKind::PlayFromGraveyard(PlayedFrom::GraveyardLands(of)) = self.of_kind {
            Some(&of.lands)
        } else {
            None
        }
    }

    /// "Once during each of your turns, you may play a [card] you own from outside the game or from
    /// your graveyard.": as [`Ability::play_from_graveyard_each_turn`], but the one card of each turn
    /// may also come from outside the game (see [CR 400.11b]), a land or a spell that `play` accepts,
    /// cast for its costs at the time it could be cast from a hand. The card is chosen as it is
    /// played, and the others stay outside the game. The permission says nothing more of the card
    /// played. The Holodeck.
    ///
    /// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
    pub const fn play_from_graveyard_or_outside_each_turn(play: &'static GraveyardPlay) -> Ability {
        assert!(
            play.changed.is_empty(),
            "a card played from outside the game gains nothing"
        );
        Ability {
            of_kind: OfKind::PlayFromGraveyard(PlayedFrom::GraveyardOrOutside(play)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// Whether this is [`Ability::play_from_graveyard_or_outside_each_turn`].
    #[inline]
    pub const fn plays_from_outside(&self) -> bool {
        matches!(
            self.of_kind,
            OfKind::PlayFromGraveyard(PlayedFrom::GraveyardOrOutside(_))
        )
    }

    /// The terms of [`Ability::play_from_graveyard_each_turn`] or
    /// [`Ability::play_from_graveyard_or_outside_each_turn`], if this is one.
    pub const fn graveyard_play(&self) -> Option<&'static GraveyardPlay> {
        if let OfKind::PlayFromGraveyard(from) = self.of_kind {
            Some(from.play())
        } else {
            None
        }
    }
}
