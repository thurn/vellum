//! Replacement effects a static ability makes: what event they replace and what happens
//! instead.

use crate::Amount;
use crate::cost::CostPart;
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::filter::Filter;

mod as_copy;
mod chosen_kind;
mod copied;
mod countered;
mod created;
mod damage_match;
mod dealt_to;
mod destroyed;
mod discarded;
mod draws;
mod entering;
mod entry_choice;
mod next_enter;
mod numbers;
mod of_ability;
mod put_into;
mod redirected_amount;
mod replaced;
mod rewrite;
mod searched;
mod this_dies;
mod turned_up;
mod turns;
mod untapping;
pub use chosen_kind::ChosenKind;
pub use damage_match::DamageMatch;
pub use draws::Draws;
pub use entry_choice::EntryAction;
pub use numbers::AddedToken;
pub use redirected_amount::RedirectedAmount;
pub use replaced::Replaced;
pub use rewrite::Rewrite;

/// A replacement effect of a static ability
/// ([CR 614.1](https://yawgatog.com/resources/magic-rules/#R6141)): "Some continuous effects
/// are replacement effects." It is what it replaces ([`Replaced`]) and what happens instead
/// ([`Rewrite`]). Whether it applies at a given moment is also its ability's
/// [`condition`](crate::Ability::condition), and a [`Rewrite::Instead`] or [`Rewrite::Also`] is its
/// ability's [`body`](crate::Ability::body).
///
/// The engine applies the pairs it has code for and refuses the rest when it builds a game's
/// card table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Replacement {
    pub replaces: Replaced,
    pub rewrite: Rewrite,
}

impl Replacement {
    /// No replacement: the ability is of another kind.
    pub const NONE: Replacement = Replacement {
        replaces: Replaced::None,
        rewrite: Rewrite::None,
    };

    /// "If damage is prevented this way, [effect]": what a shield of the same face does right after
    /// it prevents damage ([`crate::DamageInstruction::PreventDamage`]'s `then`). The ability's body is the
    /// effect, and [`Amount::Carried`] in it is the amount prevented. It replaces nothing by
    /// itself.
    pub const IF_PREVENTED: Replacement = Replacement {
        replaces: Replaced::None,
        rewrite: Rewrite::Also,
    };

    /// "[Effect] if it regenerates this way": what a regeneration shield of the same face does as it
    /// replaces a destruction ([`crate::effect::build::regenerate_then`]). As
    /// [`Replacement::IF_PREVENTED`], it replaces nothing by itself, and the ability's body is the
    /// effect.
    pub const IF_REGENERATED: Replacement = Replacement::IF_PREVENTED;

    /// "If you would planeswalk, instead look at the top two cards of your planar deck, put one
    /// on the bottom of your planar deck and the other on top, then planeswalk."
    pub const ORDER_PLANAR_TOP_TWO: Replacement = Replacement {
        replaces: Replaced::Planeswalk,
        rewrite: Rewrite::OrderPlanarTopTwo,
    };

    /// A replacement of how the permanent with the ability enters.
    pub const fn this_enters(rewrite: Rewrite) -> Replacement {
        Replacement {
            replaces: Replaced::ThisEnters,
            rewrite,
        }
    }

    /// "This enters tapped unless you control N or fewer other lands." (Seachrome Coast)
    pub const fn enters_tapped_unless_few_lands(n: u8) -> Replacement {
        Replacement::this_enters(Rewrite::EntersTappedUnlessFewLands(n))
    }

    /// "This enters tapped unless you control N or more other [permanents the filter
    /// accepts]" (Mystic Sanctuary), or with N of one, "unless you control a [permanent the
    /// filter accepts]" (Castle Vantress). The filter is read for the entering permanent's
    /// controller and need not say "you control".
    pub const fn enters_tapped_unless_you_control(n: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::EntersTappedUnlessYouControl(n, filter))
    }

    /// "As this enters, you may pay N life. If you don't, it enters tapped." (Soporific
    /// Springs)
    pub const fn enters_tapped_unless_pay_life(n: u8) -> Replacement {
        Replacement::this_enters(Rewrite::EntersTappedUnlessPayLife(n))
    }

    /// "You may have this enter tapped. If you do, you get N [kind] counters." (Mariposa
    /// Military Base)
    pub const fn enters_tapped_for_counters(kind: CounterKind, count: u8) -> Replacement {
        Replacement::this_enters(Rewrite::EnterTappedForCounters(kind, count))
    }

    /// "If this would enter, [cost] instead. If you do, put this onto the battlefield. If you
    /// don't, put it into its owner's graveyard." (Lotus Vale, Scorched Ruins: "sacrifice two
    /// untapped lands"). Its controller pays the cost if they can, and it never enters if they
    /// can't. The cost is the discard of cards from their hand, the sacrifice of permanents they
    /// control, or the exile of X cards from their graveyard, where X is the X of the spell that
    /// becomes the permanent and 0 for any other (see [CR 107.3m]): a number of them that a filter
    /// accepts. The engine's card table refuses any other.
    ///
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    pub const fn enters_unless(cost: &'static CostPart) -> Replacement {
        Replacement::this_enters(Rewrite::EntersUnless { cost, may: false })
    }

    /// "If [players] would put a land onto the battlefield, that player instead puts that land onto
    /// the battlefield then sacrifices a land of their choice." (Land Equilibrium). The sacrifice
    /// follows at once, before anything else is done, and may be of the object that entered.
    pub const fn entering_costs_sacrifice(
        players: Players,
        objects: &'static Filter,
        sacrificed: &'static Filter,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::EntersFor { objects, players },
            rewrite: Rewrite::ThenSacrifice(sacrificed),
        }
    }

    /// "If this would enter, you may [cost] instead. If you do, put this onto the battlefield.
    /// If you don't, put it into its owner's graveyard." (Mox Diamond: "discard a land card").
    /// As [`Replacement::enters_unless`], but its controller may decline to pay.
    pub const fn enters_unless_you_may(cost: &'static CostPart) -> Replacement {
        Replacement::this_enters(Rewrite::EntersUnless { cost, may: true })
    }

    /// "As this enters, you lose this much life" (Lich), a replacement effect
    /// ([CR 614.1c](https://yawgatog.com/resources/magic-rules/#R6141c)): "Effects that read
    /// '... As [this permanent] enters . . . ,' ... are replacement effects." It isn't a
    /// trigger, so nothing can respond to the loss.
    pub const fn loses_life_as_enters(amount: &'static Amount) -> Replacement {
        Replacement::this_enters(Rewrite::LoseLifeAsEnters(amount))
    }

    /// "This enters with N [kind] counters on it" (Dark Depths), or "with X [kind] counters"
    /// (Chalice of the Void, Walking Ballista), a replacement effect
    /// ([CR 614.1c]): "Effects that read '[This permanent] enters with . . . ,' 'As [this
    /// permanent] enters . . . ,' or '[This permanent] enters as . . . ' are replacement
    /// effects." A permanent that becomes a copy of it without entering does not get them.
    /// X is the X of the spell that became the permanent, and zero for a permanent that was
    /// not cast ([CR 107.3m]): "the value of X for that ability is the same as the value of X
    /// for that spell". The amount may also count the cards exiled with it, which as it
    /// enters are the cards exiled to pay the cost of the spell that became it (Murktide
    /// Regent's "for each instant and sorcery card exiled with it"; see [CR 607.2q]). The
    /// amount can also add up the mana values of cards in a graveyard (Inferno Project), count
    /// permanents before this one enters, multiply that count
    /// ([`Amount::Times`]), or take the greatest count across players ([`Amount::Most`]). A
    /// number minus X ([`Amount::Difference`]) is no counters where X is larger.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    /// [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q
    pub const fn enters_with_counters(kind: CounterKind, n: &'static Amount) -> Replacement {
        Replacement::this_enters(Rewrite::EntersWithCounters(kind, n))
    }

    /// "As this creature transforms into [name]": `rewrite` is done as this permanent transforms
    /// to the face with the ability ([`Replaced::ThisTransforms`]).
    pub const fn this_transforms(rewrite: Rewrite) -> Replacement {
        Replacement {
            replaces: Replaced::ThisTransforms,
            rewrite,
        }
    }

    /// "As this enters, choose a color" (or a creature type, or a card name)
    /// ([CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a)): "If a replacement
    /// effect that modifies how a permanent enters the battlefield requires a choice, that
    /// choice is made before the permanent enters the battlefield." The permanent remembers
    /// the value for as long as it stays.
    pub const fn choose_as_enters(kind: ChosenKind) -> Replacement {
        Replacement::this_enters(Rewrite::Choose(kind, None))
    }

    /// "If [players] would draw a card, [the ability's body] instead."
    pub const fn draws(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::Each),
            rewrite: Rewrite::Instead,
        }
    }

    /// "If [players] would draw a card except the first one they draw in each of their draw
    /// steps, [the ability's body] instead." In the body, "that player" is the player who
    /// would draw.
    pub const fn draws_except_first_in_draw_step(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::ExceptFirstInDrawStep),
            rewrite: Rewrite::Instead,
        }
    }

    /// "If a cycling ability of another nonland card would cause [players] to draw a card,
    /// instead [the ability's body]." In the body, [`Objects::TriggeredOn`] is the cycled card.
    pub const fn draws_from_cycling_other_nonland(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::FromCyclingOtherNonland),
            rewrite: Rewrite::Instead,
        }
    }

    /// "If [players] would draw one or more cards, they draw that many cards plus N instead."
    pub const fn draws_plus(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::DrawOfAny(players),
            rewrite: Rewrite::Plus(n),
        }
    }
}
