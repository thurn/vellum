//! Replacement effects a static ability makes: what event they replace and what happens
//! instead.

use crate::Amount;
use crate::characteristics::{Keywords, Subtype, Types};
use crate::continuous::Duration;
use crate::cost::CostPart;
use crate::counter::CounterKind;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::{AbilityIx, ExceptIx};

mod as_copy;
mod chosen_kind;
mod created;
mod damage_match;
mod dealt_to;
mod destroyed;
mod discarded;
mod draws;
mod entry_choice;
mod next_enter;
mod numbers;
mod of_ability;
mod put_into;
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
    /// Whether its permanent's controller is asked something as the permanent enters
    /// ([`Rewrite::asks_as_enters`]): not by what happens as it transforms.
    pub const fn asks_as_enters(&self) -> bool {
        !matches!(self.replaces, Replaced::ThisTransforms) && self.rewrite.asks_as_enters()
    }

    /// No replacement: the ability is of another kind.
    pub const NONE: Replacement = Replacement {
        replaces: Replaced::None,
        rewrite: Rewrite::None,
    };

    /// "If damage is prevented this way, [effect]": what a shield of the same face does right after
    /// it prevents damage ([`crate::Effect::PreventDamage`]'s `then`). The ability's body is the
    /// effect, and [`Amount::Carried`] in it is the amount prevented. It replaces nothing by
    /// itself.
    pub const IF_PREVENTED: Replacement = Replacement {
        replaces: Replaced::None,
        rewrite: Rewrite::Also,
    };

    /// "This enters tapped."
    pub const ENTERS_TAPPED: Replacement = Replacement::this_enters(Rewrite::EntersTapped);

    /// "[Objects] enter tapped", from a permanent already on the battlefield.
    pub const fn enter_tapped(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersTapped,
        }
    }

    /// "This enters prepared" (see CR 723.3a).
    pub const ENTERS_PREPARED: Replacement = Replacement::this_enters(Rewrite::EntersPrepared);

    /// "If it's neither day nor night, it becomes day as this creature enters"
    /// ([`Rewrite::BecomesDay`]): Firmament Sage's and Brimstone Vandal's.
    pub const BECOMES_DAY_AS_ENTERS: Replacement = Replacement::this_enters(Rewrite::BecomesDay);

    /// If you would begin your turn while this permanent is tapped, you may skip that turn
    /// instead. If you do, untap this permanent.
    pub const SKIP_TURN_TO_UNTAP: Replacement = Replacement {
        replaces: Replaced::BeginTurn,
        rewrite: Rewrite::MaySkipTurnToUntap,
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

    /// "If this would enter, [cost] instead. If you do, put this onto the battlefield. If you
    /// don't, put it into its owner's graveyard." (Lotus Vale, Scorched Ruins: "sacrifice two
    /// untapped lands"). Its controller pays the cost if they can, and it never enters if they
    /// can't. The cost is the discard of cards from their hand or the sacrifice of permanents
    /// they control, a number of them that a filter accepts: the engine's card table refuses any
    /// other.
    pub const fn enters_unless(cost: &'static CostPart) -> Replacement {
        Replacement::this_enters(Rewrite::EntersUnless { cost, may: false })
    }

    /// "If this would enter, you may [cost] instead. If you do, put this onto the battlefield.
    /// If you don't, put it into its owner's graveyard." (Mox Diamond: "discard a land card").
    /// As [`Replacement::enters_unless`], but its controller may decline to pay.
    pub const fn enters_unless_you_may(cost: &'static CostPart) -> Replacement {
        Replacement::this_enters(Rewrite::EntersUnless { cost, may: true })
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
    /// amount can also count permanents before this one enters, multiply that count
    /// ([`Amount::Times`]), or take the greatest count across players ([`Amount::Most`]).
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

    /// "Each other [objects] enters with an additional [n] [kind] counters on it": Grumgully,
    /// the Generous's "Each other non-Human creature you control enters with an additional
    /// +1/+1 counter on it." and Metallic Mimic's "Each other creature you control of the chosen
    /// type ...". The filter is read for the permanent's controller, of the entering object as
    /// it would exist on the battlefield ([CR 614.12]): "To determine which replacement effects
    /// apply and how they apply, check the characteristics of the permanent as it would exist
    /// on the battlefield". The permanent with the ability is not yet on the battlefield as it
    /// enters itself, so its own ability never gives it counters. The amount is
    /// [`Amount::Fixed`], [`Amount::PlayersWho`] ("for each opponent who lost life this turn"),
    /// the lands that entered under your control this turn, or an [`Amount::Count`] of permanents
    /// ("for each Angel you already control": Giada, Font of Hope), which counts the permanent
    /// with the ability and not the one entering, or an [`Amount::ManaSpentFrom`] of
    /// [`Objects::Those`], the permanent entering: "for each mana from a Treasure spent to cast
    /// them" (Kalain, Reclusive Painter). The card table refuses any other.
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    pub const fn others_enter_with_counters(
        objects: &'static Filter,
        kind: CounterKind,
        n: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersWithCounters(kind, n),
        }
    }
}

/// The event a replacement effect replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Replaced {
    /// "You" learning ([CR 701.48a](https://yawgatog.com/resources/magic-rules/#R70148a)),
    /// "you" being the owner of the card with the ability, which works in a graveyard.
    Learn,
    /// No event.
    None,
    /// The permanent with the ability entering the battlefield
    /// ([CR 614.1c](https://yawgatog.com/resources/magic-rules/#R6141c)): "Effects that read
    /// '[This permanent] enters with . . . ,' 'As [this permanent] enters . . . ,' or '[This
    /// permanent] enters as . . . ' are replacement effects."
    /// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)): "Some replacement
    /// effects modify how a permanent enters the battlefield. ... Such effects may come from
    /// the permanent itself if they affect only that permanent".
    ThisEnters,
    /// A card drawn by these players, "you" being the permanent's controller
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
    /// word 'instead' are replacement effects." It applies even to a draw from an empty
    /// library ([CR 121.6a](https://yawgatog.com/resources/magic-rules/#R1216a)): "An effect
    /// that replaces a card draw is applied even if no cards could be drawn because there are
    /// no cards in the affected player's library." Which of their draws it replaces is
    /// [`Draws`].
    Draw(Players, Draws),
    /// An object the filter accepts, read for the permanent's controller, being put into a
    /// zone from any zone.
    PutInto(&'static Filter, Zone),
    /// [`Replaced::PutInto`], but not of a card discarded to pay for its own cycling ability:
    /// "and it wasn't cycled" ([`Replacement::put_into_not_cycled`]).
    PutIntoNotCycled(&'static Filter, Zone),
    /// A permanent the filter accepts, read for the controller of the one with the ability,
    /// dying ([CR 700.4](https://yawgatog.com/resources/magic-rules/#R7004)): "The term dies
    /// means “is put into a graveyard from the battlefield.”"
    Dies(&'static Filter),
    /// An object the filter accepts entering the battlefield from any zone, other than the
    /// permanent with the ability. The filter is read for the permanent's controller and asked
    /// of the object as it would exist on the battlefield
    /// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)): "To determine which
    /// replacement effects apply and how they apply, check the characteristics of the
    /// permanent as it would exist on the battlefield". With `not_cast`, only an object that
    /// is not the permanent a resolving spell becomes ("and it wasn't cast").
    Enters {
        objects: &'static Filter,
        not_cast: bool,
    },
    /// The controller of this permanent beginning their turn.
    BeginTurn,
    /// One of these players beginning an extra turn ([`Replacement::skips_extra_turns`]).
    BeginExtraTurn(Players),
    /// Damage a source would deal to a permanent or a player, of the sources, recipients and
    /// kind of damage the [`DamageMatch`] accepts
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use
    /// the word 'instead' are replacement effects." With [`Rewrite::Multiply`], "it deals
    /// double (triple) that damage instead" (Furnace of Rath, Fiery Emancipation); with
    /// [`Rewrite::Plus`], "it deals that much damage plus N instead" (Torbran, Thane of Red
    /// Fell). With [`Rewrite::PreventAll`], [`Rewrite::Prevent`], [`Rewrite::PreventAndMill`] and
    /// [`Rewrite::PreventAndBothDrawHalf`], a prevention effect.
    Damage(&'static DamageMatch),
    /// Damage any source would deal to these players, "you" being the permanent's controller.
    /// With [`Rewrite::PreventAll`], a prevention effect
    /// ([CR 615.1a](https://yawgatog.com/resources/magic-rules/#R6151a)): "Effects that use
    /// the word “prevent” are prevention effects."
    DamageTo(Players),
    /// Damage any source would deal to the permanent with the ability: "If damage would be
    /// dealt to [this permanent]", with [`Rewrite::PreventAndAddCounters`]
    /// ([`Replacement::prevents_damage_for_counters`]).
    /// With [`Rewrite::PreventAndTrigger`], a reflexive ability triggers for it instead
    /// ([`Replacement::prevents_damage_then`]).
    DamageToThis,
    /// Noncombat damage to the permanent with the ability. Counters are put only for damage
    /// this ability actually prevents ([`Replacement::prevents_noncombat_damage_for_counters`]).
    NoncombatDamageToThis,
    /// The removal, because of damage, of all loyalty counters on a planeswalker the filter
    /// accepts ([`Replacement::leave_one_loyalty`]).
    AllLoyaltyFromDamage(&'static Filter),
    /// One or more tokens an effect would create under the control of `players`, "you" being
    /// the permanent's controller
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
    /// word 'instead' are replacement effects."
    Tokens {
        players: Players,
        /// "The first time you would create one or more tokens each turn"
        /// ([`Replacement::first_each_turn`]).
        first_each_turn: bool,
        /// "One or more creature tokens": only tokens with one of these types, of any type with
        /// `None` ([`Replacement::multiplies_tokens_of`]).
        of: Option<Types>,
    },
    /// [`Replaced::Tokens`] of a subtype ([`Replacement::plus_token_to_subtype`]).
    TokensOfSubtype { players: Players, subtype: Subtype },
    /// One or more counters of `kind` (of any kind with `None`) being put on a permanent the
    /// filter accepts, read for the permanent with the ability's controller. With
    /// `only_effects`, only counters an effect puts: not those of a cost (a loyalty ability's)
    /// or of a turn-based action (a Saga's lore counter as its controller's precombat main phase
    /// begins) ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that
    /// use the word 'instead' are replacement effects."
    Counters {
        objects: &'static Filter,
        kind: Option<CounterKind>,
        only_effects: bool,
        /// Who must be putting the counters, or `None` for anyone: "If you would put one or
        /// more counters on ...". An object that enters with counters has them put by the
        /// effect's chosen player, else by its controller
        /// ([CR 122.6a](https://yawgatog.com/resources/magic-rules/#R1226a)): "If the effect
        /// doesn't specify a player, the object's controller puts those counters on it."
        by: Option<Players>,
        /// The players whose counters are replaced too, or `None` where only permanents
        /// are: "on a permanent or player".
        players: Option<Players>,
    },
    /// An instruction for these players to draw one or more cards, before its individual
    /// draws (see CR 121.2a).
    DrawOfAny(Players),
    /// One of these players milling one or more cards ([`Replacement::mills_plus`]), "you"
    /// being the permanent's controller.
    Mill(Players),
    /// One of these players gaining life ([`Replacement::multiplies_life_gained`],
    /// [`Replacement::plus_life_gained`]), "you" being the permanent's controller.
    GainLife(Players),
    /// One of these players losing life, to an effect, to damage or by paying it
    /// ([`Replacement::multiplies_life_lost`]), "you" being the permanent's controller.
    LoseLife(Players),
    /// "If [player] would lose the game". Conceding and another player winning bypass this event.
    LosingGame(Players),
    /// "If your life total would be reduced to 0 or less" (see CR 119.3).
    LifeReducedToZeroOrLess,
    /// One of these players flipping one or more coins at the bidding of one instruction
    /// ([`Replacement::wins_flips`]), "you" being the permanent's controller.
    CoinFlips {
        players: Players,
        /// "The first time you flip one or more coins each turn"
        /// ([`Replacement::first_each_turn`]).
        first_each_turn: bool,
    },
    /// A permanent the filter accepts exploring, read for the controller of the one with the
    /// ability ([`Replacement::scries_before_exploring`]).
    Explore(&'static Filter),
    /// One of these players proliferating ([`Replacement::multiplies_proliferating`]), "you"
    /// being the permanent's controller.
    Proliferate(Players),
    /// One of these players surveiling, "you" being the permanent's controller
    /// ([`Replacement::surveils_more`]).
    Surveil(Players),
    /// The card the ability is on being discarded, from its owner's hand: madness's first
    /// ability ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)): "If a
    /// player would discard this card, that player discards it, but exiles it instead of
    /// putting it into their graveyard", as Fiery Temper and Anje's Ravager's cards say.
    Discarded,
    /// The card the ability is on being discarded, from its owner's hand, because of a spell or
    /// ability an opponent of its owner controls ([`crate::Ability::discarded_onto_battlefield`]):
    /// "If a spell or ability an opponent controls causes you to discard this card", as
    /// Dodecapod and Obstinate Baloth say. A cost its owner pays to cast a spell or activate an
    /// ability of their own is no such cause.
    DiscardedByOpponent,
    /// An opponent's spell or ability causes this permanent's controller to discard a card
    /// ([`Replacement::DISCARDED_TO_LIBRARY_TOP`]).
    ControllerDiscardsByOpponent,
    /// The object with the ability being put into this zone from any zone: "If [this card]
    /// would be put into a graveyard from anywhere" ([`Replacement::this_shuffled_instead`]).
    /// It applies to that object only, in each zone its ability works in
    /// ([`crate::Ability::zones`]), and a copy of it applies to the copy alone.
    ThisPutInto(Zone),
    /// The permanent with the ability dying: "If this creature would die, exile it instead"
    /// ([`Replacement::this_dies_to`], see [CR 614.1a]). Milling or discarding it is not replaced
    /// ([CR 700.4]: "The term dies means 'is put into a graveyard from the battlefield.'").
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    ThisDies,
    /// A permanent these name being destroyed ([`Replacement::if_destroyed`]).
    Destroyed(Objects),
    /// Objects entering, the next time some do ([`Replacement::next_enter_with_counters`]).
    NextEnter(&'static Filter),
    /// "As this creature transforms into [name]" ([CR 701.27i]): this permanent transforms and the
    /// face turned up is the one that has the ability, which applies "while that permanent is
    /// transforming", so nothing uses the stack. A permanent that enters with the face up does not
    /// transform. Sephiroth, One-Winged Angel's and Shinryu, Transcendent Rival's.
    ///
    /// [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
    ThisTransforms,
    /// "As this creature is turned face up" ([`Replacement::turned_face_up_with_counters`]).
    ThisTurnedFaceUp,
    /// The permanent with the ability untapping during its controller's untap step, and at no
    /// other time or by an effect ([`Replacement::untaps_by_removing`]).
    ThisUntapsInUntapStep,
    /// `players` rolling one or more dice ([`Replacement::roll_die_advantage`], CR 706.6).
    RollDie(Players),
    /// One or more tokens with any of these subtypes that would be created under the control of
    /// the permanent's controller ([`Replacement::tokens_become_one_of_each`]).
    TokensOfSubtypes(&'static [Subtype]),
    /// One or more +1/+1 counters that a modular triggered ability would put on a permanent the
    /// filter accepts ([`Replacement::plus_modular_counters`]).
    ModularCounters(&'static Filter),
    /// One of these players searching a library ([`Replacement::searches_top`]).
    SearchLibrary(Players),
}

/// What a replacement effect has happen instead of the event it replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rewrite {
    /// Nothing.
    None,
    /// The object is put into this zone instead ("exile it instead").
    ToZone(Zone),
    /// The object goes to this zone instead with one counter on it.
    ToZoneWithCounter(Zone, CounterKind),
    /// The object goes to this zone instead with the stated number of counters on it.
    ToZoneWithCounters(Zone, CounterKind, u8),
    /// The object is exiled instead, linked to the permanent with the ability as
    /// [`crate::Effect::ExileLinked`] links a card, so that another ability of it finds "the
    /// cards exiled with" it ([CR 607.2a]): "The second ability refers only
    /// to cards in the exile zone that were put there as a result of an instruction to exile
    /// them in the first ability." Then the ability's [`body`](crate::Ability::body) is done,
    /// once for each object exiled, with "you" the permanent's controller: "exile it and you gain 2
    /// life". The body asks nothing. It is done although the permanent leaves at the same time.
    /// The Darkness Crystal.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExileLinked,
    /// [`Replacement::ENTERS_UNDER_CHOSEN_OPPONENT`].
    EntersUnderChosenOpponent,
    /// It enters tapped.
    EntersTapped,
    /// It enters untapped, whatever would have it enter tapped
    /// ([`Replacement::enter_untapped`]).
    EntersUntapped,
    /// It enters tapped unless its controller controls N or fewer other lands.
    EntersTappedUnlessFewLands(u8),
    /// It enters tapped unless its controller controls N or more permanents that the filter
    /// accepts, read for that controller. It checks as the permanent enters, before it is on
    /// the battlefield, so every permanent it counts is another one, and a permanent entering
    /// at the same time is not counted.
    EntersTappedUnlessYouControl(u8, &'static Filter),
    /// As it would enter, its controller pays `cost` instead, or may if `may`; if they don't
    /// or can't, it is put into its owner's graveyard and never enters
    /// ([`Replacement::enters_unless`]).
    EntersUnless { cost: &'static CostPart, may: bool },
    /// Its controller may pay N life as it enters; if they don't, it enters tapped. Whoever
    /// puts it onto the battlefield asks its controller first.
    EntersTappedUnlessPayLife(u8),
    /// [`Replacement::enters_tapped_unless_reveal_or_control`].
    EntersTappedUnlessRevealOrControl(&'static Filter),
    /// [`Replacement::counter_if_reveal_or_control`].
    RevealOrControlCounter {
        filter: &'static Filter,
        kind: CounterKind,
        count: u8,
    },
    /// [`Replacement::enters_tapped_unless_reveal`].
    EntersTappedUnlessReveal(&'static Filter),
    /// The card returns from its owner's graveyard to the battlefield instead of the learn
    /// ([`Replaced::Learn`], [`Replacement::LEARN_RETURNS_THIS`]).
    ReturnToBattlefield,
    /// It enters with an amount of counters of a kind on it
    /// ([`Replacement::enters_with_counters`]).
    EntersWithCounters(CounterKind, &'static Amount),
    /// While this permanent is tapped, its controller may skip the turn to untap it.
    MaySkipTurnToUntap,
    /// The turn that would begin is skipped ([`Replacement::skips_extra_turns`]).
    SkipExtraTurn,
    /// The permanent is exiled instead and its controller takes an extra turn after this one
    /// ([`Replacement::EXILED_FOR_EXTRA_TURN`]).
    ExileAndTakeTurn,
    /// Remove a counter of the kind from the permanent, and untap it if one was removed
    /// ([`Replacement::untaps_by_removing`]).
    RemoveCounterToUntap(CounterKind),
    /// The ability's [`body`](crate::Ability::body) happens instead.
    Instead,
    /// Dredge N ([`Replacement::dredge`]): its owner may mill N cards instead of drawing, if
    /// their library has at least N, and the card returns from their graveyard to their
    /// hand. It works only from its owner's graveyard and is optional, so it is a choice even
    /// when it is the only replacement of the draw.
    Dredge(u8),
    /// Its controller chooses a value of this kind as it enters, which the permanent
    /// remembers ([`Replacement::choose_as_enters`]). With a filter, the kind is a card name
    /// and only the names of cards the filter accepts are offered
    /// ([`Replacement::choose_name_as_enters_among`]).
    Choose(ChosenKind, Option<&'static Filter>),
    /// Multiplies the replaced number by N, whatever it counts (damage dealt, tokens created or
    /// counters placed): "twice that many" or "double that damage" is 2.
    Multiply(u8),
    /// Adds N to the replaced number (cards drawn, tokens created, counters placed or damage
    /// dealt): "that many plus one" is 1 (Hardened Scales, Chatterfang), "that much damage
    /// plus 2" is 2 (Torbran, Thane of Red Fell).
    Plus(u8),
    /// One counter is put, however many would be ([`Replaced::Counters`] of a player), and the
    /// ability's [`body`](crate::Ability::body), a rule change for "you", starts: "If you would get
    /// one or more poison counters, instead you get one poison counter and you can't get additional
    /// poison counters this turn." Melira, the Living Cure.
    OneThenChangeRule,
    /// Creates this token beside the tokens an effect would create ([`Replaced::Tokens`]):
    /// "those tokens plus a 1/1 green Frog creature token are created instead"
    /// ([`Replacement::plus_token`]). The card lists the token among those it creates
    /// ([`crate::CardDef::tokens`]).
    PlusToken(AddedToken),
    /// [`Rewrite::PlusToken`], but only where a token of one of these card types is among those
    /// that would be created, as Worldwalker Helm's "one or more artifact tokens"
    /// ([`Replacement::plus_token_to`]).
    PlusTokenTo(crate::Types, AddedToken),
    /// "You may instead create that many [tokens] or that many [tokens]"
    /// ([`Replacement::may_create_instead`]), a replacement of token creation
    /// ([`Replaced::Tokens`]).
    MayCreateInstead(&'static [AddedToken]),
    /// The replaced tokens are not created, and that many of this one are
    /// ([`Replacement::creates_instead`]): a mandatory replacement ([CR 614.1a]).
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    CreateInstead(AddedToken),
    /// The named player creates those tokens instead ([`Replacement::tokens_created_under`]).
    CreateUnder(Players),
    /// The coins ([`Replaced::CoinFlips`]) come up heads and their player wins the flips
    /// ([`Replacement::wins_flips`]).
    WinFlips,
    /// The controller of the permanent with the ability scries N, then the event happens
    /// ([`Replaced::Explore`], [`Replacement::scries_before_exploring`]).
    ScryFirst(u8),
    /// Damage plus an amount read for the replacement's source.
    PlusAmount(&'static Amount),
    /// Raises the damage ([`Replaced::Damage`]) to an amount read for the replacement's source:
    /// "If a red source you control would deal an amount of noncombat damage less than [this]'s
    /// power to an opponent, that source deals damage equal to [this]'s power instead." It
    /// applies only to damage below the amount, never to 0 damage ([CR 120.8]): "If a source
    /// would deal 0 damage, it does not deal damage at all." Ojer Axonil, Deepest Might.
    ///
    /// [CR 120.8]: https://yawgatog.com/resources/magic-rules/#R1208
    AtLeast(&'static Amount),
    /// "You may have this enter as a copy of [an object the filter accepts] in [`zone`]", with
    /// the face's exception at `except` ([`crate::Face::excepts`]) if it has one. `tapped` is
    /// "enter tapped as a copy", only if it copies something. `when_you_do` names the face's
    /// linked "When you do" ability ([`Replacement::enter_as_copy`] and its neighbours).
    EnterAsCopy {
        of: &'static Filter,
        zone: Zone,
        tapped: bool,
        except: Option<ExceptIx>,
        when_you_do: Option<AbilityIx>,
        /// How long it stays a copy: [`Duration::Indefinite`], or "until end of turn"
        /// ([`Replacement::become_copy_as_enters`]).
        duration: Duration,
        /// [`Replacement::enter_as_copy_with_type_counters`].
        type_counters: &'static [(CounterKind, crate::Types)],
    },
    /// "You may have this enter as a copy of any [permanent the filter accepts] on the battlefield,
    /// except it enters with a [`counter`] counter on it if [the permanent passes `if_copied`]"
    /// ([`Replacement::enter_as_copy_with_counter`]).
    EnterAsCopyWithCounter {
        of: &'static Filter,
        counter: CounterKind,
        if_copied: &'static Filter,
    },
    /// "Enter as the chosen copy with that many extra counters"
    /// ([`Replacement::enter_as_copy_with_counters`]).
    EnterAsCopyWithCounters {
        of: &'static Filter,
        kind: CounterKind,
        count: &'static Amount,
    },
    /// "As this enters, it becomes your choice of [forms]": its controller chooses one of these
    /// exceptions of the face, each a power, a toughness and keywords
    /// ([`Replacement::enters_as_form`]).
    EntersAsForm(&'static [ExceptIx]),
    /// Gives an entering permanent its prepared designation (see CR 723.3a).
    EntersPrepared,
    /// "As this permanent enters, note your life total."
    NoteLifeTotal,
    /// Transform and set your life total, then lose if this permanent failed to transform.
    TransformAndSetLifeOrLose(u8),
    /// Replace that gain with the same amount of life loss for its recipient.
    LoseThatMuchLife,
    /// Exile this source first, then set the affected player's life total to the given amount.
    ExileSourceAndSetLife(&'static Amount),
    /// Prevents all of the damage ([`Replaced::DamageTo`]): "Prevent all damage that would be
    /// dealt to you." Damage that can't be prevented is still dealt (see CR 615.12).
    PreventAll,
    /// Prevents all of the damage ([`Replaced::DamageToThis`]) and puts that many counters of
    /// this kind on the permanent with the ability ([CR 615.5]): "Some prevention effects also
    /// include an additional effect, which may refer to the amount of damage that was prevented.
    /// The prevention takes place at the time the original event would have happened; the rest
    /// of the effect takes place immediately afterward." Damage that several sources deal at the
    /// same time is prevented as one event, so one total of counters is put. Damage that can't
    /// be prevented is dealt, and the counters are put all the same (see CR 615.12).
    ///
    /// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
    PreventAndAddCounters(CounterKind),
    /// [`Rewrite::PreventAndAddCounters`] with one counter for each source that would deal damage,
    /// however much, of damage to a player ([`Replaced::DamageTo`]), to this permanent
    /// ([`Replaced::DamageToThis`]), or matching [`Replaced::Damage`]. Damage that can't be
    /// prevented puts one too (see CR 615.12). Nine Lives, Ironscale Hydra.
    PreventAndPutCounter(CounterKind),
    /// While this permanent has a counter of this kind, prevent all the damage and remove that many,
    /// or all there are. The reflexive ability at this index, if any, carries the number removed.
    PreventAndRemoveCounters(CounterKind, Option<AbilityIx>),
    /// While this permanent has a counter of this kind, prevent all damage to it and remove
    /// one such counter per simultaneous damage event (see CR 615.5). Damage that can't be
    /// prevented is dealt and still removes one counter (see CR 615.12).
    PreventAndRemoveOneCounter(CounterKind),
    /// [`Rewrite::PreventAndRemoveOneCounter`] of a permanent that need not have such a counter: it
    /// prevents the damage with none left to remove. (Unbreathing Horde)
    PreventAlwaysAndRemoveOneCounter(CounterKind),
    /// Prevents all of the damage ([`Replaced::DamageToThis`]), and the ability of the face at this
    /// place, one written with [`crate::Trigger::REFLEXIVE`], triggers and carries the amount
    /// prevented ([`Amount::Carried`]): "When damage is prevented this way, this creature deals
    /// that much damage to any other target." ([CR 603.12]) Damage that several sources deal at
    /// the same time is prevented as one event, so the ability triggers once for all of it.
    /// Damage that can't be prevented is dealt and triggers nothing.
    ///
    /// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
    PreventAndTrigger(AbilityIx),
    /// Prevents all of the damage ([`Replaced::Damage`]), and these players each mill that many
    /// cards, "you" being the controller of the permanent with the ability: "prevent that damage
    /// and each opponent mills that many cards" ([`Replacement::prevents_damage_to_mill`]). As
    /// with [`Rewrite::PreventAndAddCounters`], the mill takes place immediately after the damage
    /// would have been dealt (see CR 615.5), once for all the damage dealt at that time, and
    /// also for damage that can't be prevented (see CR 615.12), which is dealt.
    PreventAndMill(Players),
    /// [`Rewrite::PreventAndMill`] with `times` as many cards as there was damage
    /// ([`Replacement::prevents_damage_to_mill_times`]).
    PreventAndMillTimes { players: Players, times: u8 },
    /// Prevents all of the damage ([`Replaced::Damage`]) that the permanent with the ability would
    /// deal to a player, and its controller and that player each draw half that many cards,
    /// rounded down ([`Replacement::prevents_damage_and_both_draw_half`]). As with
    /// [`Rewrite::PreventAndMill`], the cards are drawn immediately after the damage would have
    /// been dealt (see CR 615.5), and also for damage that can't be prevented (see CR 615.12).
    PreventAndBothDrawHalf,
    /// The player who would be dealt the damage ([`Replaced::Damage`]) mills that many cards
    /// instead. It prevents nothing, so it applies to damage that can't be prevented too.
    InsteadDamagedPlayerMills,
    /// Leaves one of the loyalty counters ([`Replaced::AllLoyaltyFromDamage`]). All the damage is
    /// still dealt.
    LeaveOneLoyalty,
    /// Prevents N of the damage ([`Replaced::Damage`]) each time a source would deal some
    /// ([`Replacement::prevents_some_damage`]).
    Prevent(u8),
    /// [`Rewrite::Prevent`] of an amount counted each time ([`Replacement::prevents_counted_damage`]).
    PreventCounted(&'static Amount),
    /// Prevent damage from each matching source to each matching recipient in excess of this
    /// amount ([`Replacement::prevents_all_but`]).
    PreventAllBut(u8),
    /// Halves the replaced number of counters ([`Replaced::Counters`]), rounded down: "half that
    /// many of each of those kinds of counters ... rounded down". One counter becomes none.
    HalveRoundedDown,
    /// They enter as copies of the permanent these name ([`Replacement::next_enter_as_copies_of`]),
    /// the one the Aura with the ability enchants ([`Replacement::enter_as_copies_of_host`]), or the
    /// one with the ability ([`Replacement::enter_as_copies_of_this`]).
    EnterAsCopyOf(Objects),
    /// Keeps the damage from reducing a life total below this ([`Replacement::damage_life_floor`]).
    DamageLifeFloor(u8),
    /// Deals the damage ([`Replaced::DamageTo`], [`Replaced::Damage`]) to this permanent instead, a redirection effect
    /// ([CR 614.9]): "Some effects replace damage dealt to one battle, creature, planeswalker, or
    /// player with the same damage dealt to another battle, creature, planeswalker, or player;
    /// such effects are called redirection effects." It is not prevention, so damage that can't
    /// be prevented is redirected too. With no such permanent on the battlefield it does
    /// nothing. The engine reads [`Objects::AttachedTo`] and [`Objects::This`].
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    DealtTo(Objects),
    /// Madness's discard ([`Replaced::Discarded`]): the card is discarded but put into exile
    /// rather than its owner's graveyard, and madness's triggered ability triggers
    /// ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)): "that player
    /// discards it, but exiles it instead of putting it into their graveyard".
    Madness,
    /// Sunburst ([CR 702.44a]): "Sunburst is a static ability that functions as an object is
    /// entering the battlefield. “Sunburst” means “If this object is entering as a creature,
    /// ignoring any type-changing effects that would affect it, it enters with a +1/+1 counter
    /// on it for each color of mana spent to cast it. Otherwise, it enters with a charge
    /// counter on it for each color of mana spent to cast it.”" Only the permanent a resolving
    /// spell becomes counts any color ([CR 702.44b]): "Sunburst adds counters only if the
    /// object with sunburst is entering the battlefield from the stack as a resolving spell".
    /// Pentad Prism, Arcbound Wanderer, Engineered Explosives and Etched Oracle have it.
    ///
    /// [CR 702.44a]: https://yawgatog.com/resources/magic-rules/#R70244a
    /// [CR 702.44b]: https://yawgatog.com/resources/magic-rules/#R70244b
    Sunburst,
    /// Compleated ([CR 702.150a]): "it instead enters the battlefield with that many loyalty
    /// counters minus two for each of those mana symbols": the Phyrexian symbols its player paid
    /// life for as they cast it ([`crate::Ability::compleated`]).
    ///
    /// [CR 702.150a]: https://yawgatog.com/resources/magic-rules/#R702150a
    Compleated,
    /// "As this enters, [take `action`] with any number of [objects `filter` accepts]. It
    /// enters with `per` +1/+1 counters on it for each one": devour sacrifices permanents and
    /// amplify reveals cards from the hand ([`EntryAction`]). [`EntryAction::Process`] adds the
    /// counters once.
    ForEach {
        action: EntryAction,
        per: u8,
        filter: &'static Filter,
    },
    /// Tribute N ([`Replacement::tribute`]): an opponent its controller chooses may have it
    /// enter with N additional +1/+1 counters.
    Tribute(u8),
    /// "You may instead create that many tokens that are copies of [the object]", a
    /// replacement of token creation ([`Replaced::Tokens`]). Its controller chooses as the
    /// tokens would be created
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
    /// word 'instead' are replacement effects."
    MayCreateCopiesOf(Objects),
    /// The object is revealed and shuffled into its owner's library instead
    /// ([`Replacement::this_shuffled_instead`]). It is revealed only from a zone where its
    /// owner alone could see it ([CR 701.20a]): "To reveal a card, show that card to all
    /// players for a brief time." Its owner shuffles once after the move, however many cards
    /// of one move went there this way.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    RevealAndShuffleIntoLibrary,
    /// That player may reveal the discarded card and put it on top of their library instead of
    /// the proposed destination ([`Replacement::DISCARDED_TO_LIBRARY_TOP`]).
    MayRevealToLibraryTop,
    /// "You may have this permanent enter with an additional [kind] counter on it", and if its
    /// controller doesn't, it gains the keywords `otherwise` for as long as it stays on the
    /// battlefield. Riot is a +1/+1 counter or haste ([CR 702.136a]): "“Riot” means “You may
    /// have this permanent enter with an additional +1/+1 counter on it. If you don't, it gains
    /// haste.”" Unleash's first ability is a +1/+1 counter or nothing ([CR 702.98a]): "“Unleash”
    /// means “You may have this permanent enter with an additional +1/+1 counter on it” and
    /// “This permanent can't block as long as it has a +1/+1 counter on it.”" Ghor-Clan
    /// Wrecker and Burning-Tree Vandal have riot; Dead Reveler and Rakdos Cackler have unleash.
    /// The choice is made before the permanent enters (see CR 614.12a).
    ///
    /// [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
    /// [CR 702.98a]: https://yawgatog.com/resources/magic-rules/#R70298a
    MayAddCounter {
        kind: CounterKind,
        otherwise: Keywords,
    },
    /// "If it's neither day nor night, it becomes day as this creature enters": the game
    /// gets the day designation as the permanent enters, which it never does once it is day
    /// or night (see CR 732.2). Becoming day for the first time is no change from night, so
    /// "whenever day becomes night or night becomes day" does not trigger (Firmament Sage's
    /// ruling). Firmament Sage and Brimstone Vandal have it.
    BecomesDay,
    /// "As this enters, look at an opponent's hand": the permanent's controller looks at the
    /// hand of one of these players, whom they choose if there are more than one, before the
    /// permanent enters and before a value it chooses with a later ability of its face
    /// ([CR 614.12a]): "If a replacement effect that modifies how a permanent enters the
    /// battlefield requires a choice, that choice is made before the permanent enters the
    /// battlefield." Only that player sees the cards ([CR 701.20e]): "Some effects instruct a
    /// player to look at one or more cards. Looking at a card follows the same rules as
    /// revealing a card, except that the card is shown only to the specified player."
    /// Arachne, Psionic Weaver has it.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    /// [CR 701.20e]: https://yawgatog.com/resources/magic-rules/#R70120e
    LookAtHand(Players),
    /// Reveal those hands and choose one qualifying revealed card's name as this enters. The
    /// permanent remembers the name as [`Rewrite::Choose`] of a card name does, and none where no
    /// card qualifies ([CR 614.1c], [`Replacement::name_from_hands_as_enters`]).
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    NameFromHands(Players, &'static Filter),
    /// Choose a permanent before entry (see CR 614.12a). [`Objects::ChosenPermanent`]
    /// names it unless the choice was declined or impossible (see CR 607.2d).
    ChoosePermanent {
        among: &'static Filter,
        optional: bool,
    },
    /// As this enters, put one counter on a matching permanent you control if able: a choice
    /// made before entry among the permanents already there, with no target (see CR 614.12a).
    /// Phylactery Lich.
    PutCounterOnControlled {
        among: &'static Filter,
        kind: CounterKind,
    },
    /// "As this creature transforms into [name], [do something]": the event happens, and the
    /// ability's [`body`](crate::Ability::body) is done with it. The body is an instruction that
    /// asks nothing, and "you" is the permanent's controller. Sephiroth, One-Winged Angel's "you
    /// get an emblem". "As this creature enters, turn [permanents] face down" says the same of a
    /// permanent's own entering ([`Replaced::ThisEnters`]), with [`crate::Effect::TurnFaceDown`]
    /// as its whole body: Ixidron.
    Also,
    /// Roll an additional die and ignore the lowest roll ([`Replacement::roll_die_advantage`]).
    ExtraDieIgnoreLowest,
    /// "As this permanent transforms into [name], attach it to a player" ([CR 701.27i]):
    /// its controller chooses a player it can enchant, who is not targeted
    /// ([`Replaced::ThisTransforms`]). Curse of Leeches.
    ///
    /// [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
    AttachToChosenPlayer,
    /// "As this creature transforms into [name], it becomes a copy of [one of `of`], except ..."
    /// ([CR 707.9]): its controller chooses one of the objects as it transforms, and `except` is
    /// an exception of the face ([`crate::Face::excepts`]). With none, it copies nothing. The
    /// ability's [`body`](crate::Ability::body), which asks nothing, is done either way.
    /// Olag, Ludevic's Hubris.
    ///
    /// [CR 707.9]: https://yawgatog.com/resources/magic-rules/#R7079
    BecomeCopyOf { of: Objects, except: ExceptIx },
    /// Choose a number in `min..=max` at random as this enters (see CR 614.1c), stored as
    /// [`ChosenKind::Number`] with no player decision.
    ChooseRandomNumber { min: u32, max: u32 },
    /// Creates that many of this token beside the tokens an effect would create
    /// ([`Replacement::plus_token_each`]).
    PlusTokenEach(AddedToken),
    /// Creates that many of each of these tokens instead of the tokens of the replaced subtypes
    /// ([`Replaced::TokensOfSubtypes`]).
    ReplaceWithTokens(&'static [AddedToken]),
    /// It enters with one counter of the kind its controller chooses among these
    /// ([`Replacement::enters_with_choice_of_counters`]).
    EntersWithChoiceOfCounters(&'static [CounterKind]),
    /// Takes N from the counters put, to none at the least ("that many minus one").
    Minus(u8),
    /// Puts that many of these counters on it instead ([`Replacement::damage_as_counters`]).
    AsCounters(CounterKind),
    /// Searches the top N cards of the library instead ([`Replacement::searches_top`]).
    SearchTop(u8),
    /// This permanent enters with one counter for each of `count` distinct kinds chosen from
    /// `kinds` by its controller ([`Replacement::enters_with_counter_choice`]).
    EntersWithCounterChoice {
        kinds: &'static [CounterKind],
        count: u8,
    },
}
