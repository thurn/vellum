//! The terms of a permanent's permission to cast the cards it exiled
//! ([`Governed::CastExiledWithThis`], [`Governed::CastOwnedExiledWithThis`],
//! [`Governed::PlayExiledFreeOnceOnYourTurn`], [`Governed::PlayLinkedOneSpellPerTurn`],
//! [`Governed::PlayOwnExiledWithThis`], [`Governed::OneForeignCastFromLinkedExile`],
//! [`Governed::LinkedPlayOnOwnTurn`], [`Governed::LinkedCast`]).

use crate::CounterKind;
use crate::filter::Filter;

use super::Governed;
use super::spell_words::spells;

/// What a permanent says of casting the cards exiled with it ([CR 601.3]): "A player can begin to
/// cast a spell only if a rule or effect allows that player to cast it".
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one sentence the permission may say"
)]
pub struct ExiledCasts {
    /// "You may cast them as though they had flash."
    pub flash: bool,
    /// "Mana of any type can be spent to cast those spells", for their `{C}` symbols too.
    pub any_mana: bool,
    /// "You may spend mana as though it were mana of any color to cast it", which pays no `{C}`.
    pub any_color: bool,
    /// "You may spend mana from snow sources as though it were mana of any color to cast those
    /// spells", which pays no `{C}` either.
    pub snow_as_any_color: bool,
    /// "You may play cards exiled with this creature": their land cards too, each as one of the
    /// player's land plays (see CR 305.9).
    pub lands: bool,
    /// "If you cast a spell this way, pay life equal to its mana value rather than pay its mana
    /// cost", an alternative cost (see CR 118.9), so no other may be paid for it.
    pub pay_life: bool,
    /// "From among cards you own", and the spells it allows, read of the face being cast. None
    /// for a permission that allows every card, whoever owns it.
    pub owned: Option<Filter>,
    /// "Lands and noncreature spells from among cards you exiled": the spells it allows, read of the
    /// face being cast, of cards that anyone owns ([`Governed::PlayFromYourExile`]). None for a
    /// permission that allows every spell.
    pub spells: Option<Filter>,
    /// "If you cast a spell this way, that creature enters with a finality counter on it": the
    /// kind of counter and how many.
    pub enters_with: Option<(CounterKind, u8)>,
    /// "Without paying its mana cost", an alternative cost (see CR 118.9) and the only way this
    /// permission lets a spell be cast.
    pub free: bool,
    /// "Once during each of your turns": the permanent lets its controller play one card on each
    /// of their turns.
    pub once_on_your_turn: bool,
    /// "You can't cast more than one spell this way each turn": the permanent lets each player who
    /// controls it cast one spell each turn, and play lands as usual.
    pub one_spell_each_turn: bool,
    /// "Cards they exiled with this": each player the rule change applies to may play the cards
    /// that they exiled themselves, and nobody plays another player's.
    pub own: bool,
    /// "Cards they exiled with this artifact this turn": as [`Self::own`], of face-up cards and
    /// only on the turn that they were exiled.
    pub own_this_turn: bool,
    /// "During each player's turn, that player may cast a spell from among the cards they don't own
    /// exiled with this": one spell for the active player on the turn.
    pub one_foreign_spell: bool,
    /// "During each player's turn, that player may play a land or cast a spell from among cards
    /// exiled with this": one card for the active player on the turn, whoever owns it.
    pub one_play_on_own_turn: bool,
    /// "Spells you cast this way cost {N} less to cast": the generic mana taken off, 0 for none.
    pub less: u8,
    /// The limits of a [`Governed::LinkedCast`] that asks for no cost beside a spell's others.
    pub linked: Option<&'static super::LinkedCast>,
    /// "You may play a card exiled with [this]": one card (land or spell, or with
    /// [`Self::spells`] a spell it accepts), ending the resolved permission as soon as a card is
    /// played under it.
    pub one_play: bool,
}

impl ExiledCasts {
    /// "You may cast cards exiled with this": every card, for its own costs.
    pub const PLAIN: ExiledCasts = ExiledCasts {
        flash: false,
        any_mana: false,
        any_color: false,
        snow_as_any_color: false,
        lands: false,
        pay_life: false,
        owned: None,
        spells: None,
        enters_with: None,
        free: false,
        once_on_your_turn: false,
        one_spell_each_turn: false,
        own: false,
        own_this_turn: false,
        one_foreign_spell: false,
        one_play_on_own_turn: false,
        less: 0,
        linked: None,
        one_play: false,
    };
}

impl Governed {
    /// The rule change that has a game reckon what a spell costs, for a permission that takes some of
    /// it off ([`ExiledCasts::less`]). The game's table numbers it beside the permission, and no
    /// player is ever under it.
    pub(crate) const fn prices_exiled_casts(&self) -> Option<&'static super::RuleChange> {
        if let Governed::PlayExiledWithThisForLess(less) = *self {
            super::next_spell_costs_less_rule(less)
        } else {
            None
        }
    }

    /// The terms of a permission to cast the cards exiled with a permanent, if this is one. None for
    /// one that asks for a cost beside a spell's others, whose casts are ways of their own
    /// ([`Governed::added_grant`]).
    pub const fn exiled_casts(&self) -> Option<ExiledCasts> {
        if let Governed::CastExiledWithThis {
            flash,
            any_mana,
            lands,
            pay_life,
        } = *self
        {
            Some(ExiledCasts {
                flash,
                any_mana,
                lands,
                pay_life,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::PlayExiledWithThis = *self {
            Some(ExiledCasts {
                any_color: true,
                lands: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::PlayExiledWithThisForLess(less) = *self {
            Some(ExiledCasts {
                lands: true,
                less,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::PlayOneExiledWithThis = *self {
            Some(ExiledCasts {
                lands: true,
                one_play: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::CastOneExiledWithThis(spells) = *self {
            Some(ExiledCasts::one_of(spells))
        } else if let Governed::PlayOwnedExiledWithThis = *self {
            Some(ExiledCasts {
                lands: true,
                owned: Some(Filter::Any),
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::CastOwnedExiledWithThis {
            spells,
            enters_with,
        } = *self
        {
            Some(ExiledCasts {
                owned: Some(spells),
                enters_with,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::PlayExiledFreeOnceOnYourTurn = *self {
            Some(ExiledCasts {
                lands: true,
                free: true,
                once_on_your_turn: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::PlayLinkedOneSpellPerTurn = *self {
            Some(ExiledCasts {
                lands: true,
                one_spell_each_turn: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::PlayOwnExiledWithThis = *self {
            Some(ExiledCasts {
                lands: true,
                own: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::OneForeignCastFromLinkedExile = *self {
            Some(ExiledCasts {
                any_mana: true,
                one_foreign_spell: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::LinkedPlayOnOwnTurn = *self {
            Some(ExiledCasts {
                any_color: true,
                lands: true,
                one_play_on_own_turn: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::PlayOwnExiledThisTurn = *self {
            Some(ExiledCasts {
                lands: true,
                own_this_turn: true,
                ..ExiledCasts::PLAIN
            })
        } else if let Governed::LinkedCast(linked) = *self
            && linked.extra.is_empty()
        {
            Some(ExiledCasts {
                free: linked.free,
                linked: Some(linked),
                ..ExiledCasts::PLAIN
            })
        } else {
            None
        }
    }
}

impl ExiledCasts {
    /// One spell that `spells` accepts, which ends the permission
    /// ([`Governed::CastOneExiledWithThis`]).
    const fn one_of(spells: Filter) -> ExiledCasts {
        ExiledCasts {
            spells: Some(spells),
            one_play: true,
            ..ExiledCasts::PLAIN
        }
    }
}

/// A permission to play or cast cards from exile, in words, as
/// [`RuleChange::words`](super::RuleChange::words) says it of a player.
pub(super) fn from_exile_words(what: Governed) -> String {
    if let Governed::PlayExiledFreeOnceOnYourTurn = what {
        "able to play a card a permanent exiled for free once each turn"
    } else if let Governed::PlayLinkedOneSpellPerTurn = what {
        "able to play lands and cast one spell each turn from among the cards a permanent exiled"
    } else if let Governed::PlayExiledWithThis = what {
        "able to play the cards a permanent exiled"
    } else if let Governed::PlayExiledWithThisForLess(_) = what {
        "able to play the cards a permanent exiled for less mana"
    } else if let Governed::PlayOneExiledWithThis = what {
        "able to play a card a permanent exiled"
    } else if let Governed::CastOneExiledWithThis(_) = what {
        "able to cast one of the cards a permanent exiled"
    } else if let Governed::PlayOwnedExiledWithThis = what {
        "able to play the cards they own that a permanent exiled"
    } else if let Governed::CastOncePerType(_) = what {
        "able to cast one free spell of each nonland card type from among exiled cards"
    } else if let Governed::PlayOwnExiledWithThis = what {
        "able to play the cards they exiled with a permanent"
    } else if let Governed::OneForeignCastFromLinkedExile = what {
        "able to cast one of the cards they don't own that a permanent exiled on their turn"
    } else if let Governed::LinkedPlayOnOwnTurn = what {
        "able to play one of the cards a permanent exiled on their turn"
    } else if let Governed::PlayOwnExiledThisTurn = what {
        "able to play the cards they exiled with a permanent this turn"
    } else if let Governed::LinkedCast(_) = what {
        "able to cast some of the cards a permanent exiled"
    } else if let Governed::LookAtExiledWithThis = what {
        "able to look at cards exiled with a permanent"
    } else if let Governed::PlayFromExile { .. } = what {
        "able to play some exiled cards"
    } else if let Governed::CastFromExile { .. } = what {
        "able to cast some exiled cards"
    } else if let Governed::PlayFromExileOnceEachTurn { .. } = what {
        "able to play one of some exiled cards each turn"
    } else if let Governed::PlayFromYourExile { .. } = what {
        "able to play some of the cards they exiled"
    } else {
        "able to cast the cards a permanent exiled"
    }
    .to_owned()
}

/// A permission to use the top card of a library or an opponent's hand, in words, other than the
/// plain one to cast the top card.
pub(super) fn from_library_words(what: Governed) -> String {
    if let Governed::CastFromLibraryTopOnceEachTurn { spells } = what {
        format!("{} once each turn", library_top_words(spells, false))
    } else if let Governed::PlayFromLibraryTopOnceEachTurn { cards } = what {
        format!(
            "{} or play a land once each turn",
            library_top_words(cards, false)
        )
    } else if let Governed::CastFromLibraryTopWithParts { spells, .. } = what {
        format!("{} for another cost", library_top_words(spells, false))
    } else if let Governed::CastFromLibraryTopWithHaste(spells) = what {
        format!("{} with haste", library_top_words(spells, false))
    } else if let Governed::CastTopWithCounter { spells, .. } = what {
        format!("{} with a counter", library_top_words(spells, false))
    } else if let Governed::PlotFromLibraryTop = what {
        "able to plot nonland cards from the top of their library".to_owned()
    } else if let Governed::PlayFromHandOf { .. } = what {
        "able to play cards from an opponent's hand".to_owned()
    } else {
        "able to play cards from the top of an opponent's library".to_owned()
    }
}

/// "Able to cast [spells] from the top of their library", which may cost life instead of mana.
pub(super) fn library_top_words(filter: Filter, pay_life: bool) -> String {
    let price = if pay_life {
        " for life equal to their mana values"
    } else {
        ""
    };
    format!(
        "able to cast {} from the top of their library{price}",
        spells(filter)
    )
}
