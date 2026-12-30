//! What happens instead of the event that a replacement effect replaces.

use super::{AddedToken, ChosenKind, EntryAction, RedirectedAmount};
#[cfg(doc)]
use super::{Replaced, Replacement};
use crate::Amount;
use crate::ability::CounterKeyword;
use crate::characteristics::Keywords;
use crate::characteristics::Subtype;
use crate::continuous::Duration;
use crate::cost::CostPart;
use crate::counter::CounterKind;
use crate::effect::Objects;
use crate::effect::Players;
use crate::effect::Recipients;
use crate::effect::ReplacementRoll;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::AbilityIx;
use crate::index::ExceptIx;
use crate::index::GrantIx;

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
    /// "Exile it instead. When you do, [effect]": the object is exiled, and the face's reflexive
    /// ability at this place then triggers, once for each object this replacement exiled
    /// ([CR 603.12]). One that another replacement applied to instead triggers nothing
    /// ([`Replacement::exiles_dying_then`]). Head of the Hunt.
    ///
    /// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
    ExileThenTrigger(AbilityIx),
    /// "Exile it instead. Return it to the battlefield under its owner's control at the beginning of
    /// the next end step": the object is exiled, and the face's delayed ability at this place then
    /// waits, one for each permanent this replacement exiled, about the card it became
    /// ([CR 603.7a]): "Delayed triggered abilities are created during the resolution of spells or
    /// abilities, as the result of a replacement effect being applied". A token ceases to exist in
    /// exile, so none waits for it. For a replacement that a resolved spell or ability leaves behind
    /// ([`Replacement::exiles_dying_until_end_step`]). Cosmic Intervention.
    ///
    /// [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
    ExileUntilNextEndStep(AbilityIx),
    /// [`Replacement::ENTERS_UNDER_CHOSEN_OPPONENT`].
    EntersUnderChosenOpponent,
    /// They enter under this player's control instead ([`Replacement::enter_under`]).
    EntersUnder(Players),
    /// It enters tapped.
    EntersTapped,
    /// Another permanent enters tapped and attacking what its controller chooses
    /// ([`Replacement::enter_tapped_and_attacking`]).
    EntersTappedAndAttacking,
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
    /// Its controller may have it enter tapped; if they do, they get N counters of this kind
    /// ([`Replacement::enters_tapped_for_counters`]).
    EnterTappedForCounters(CounterKind, u8),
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
    /// Its controller rolls dice as it enters, and it enters with as many +1/+1 counters as their
    /// results add up to ([`Replacement::enters_with_rolled_counters`]).
    EnterWithRolledCounters(ReplacementRoll),
    /// [`Rewrite::EntersWithCounters`], and it is the given creature type in addition to its
    /// other types for as long as it stays on the battlefield ([CR 614.1c]). Master Biomancer.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    EntersWithCountersAs(CounterKind, &'static Amount, Subtype),
    /// [`Rewrite::EntersWithCounters`], and it enters with the given keywords for as long as it
    /// stays on the battlefield ([CR 614.1c], [`Replacement::enters_with_counters_and`]).
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    EntersWithCountersAnd(CounterKind, &'static Amount, Keywords),
    /// [`Rewrite::EntersWithCounters`], and it enters with an ability its face lists, for as long
    /// as it stays on the battlefield ([CR 614.1c],
    /// [`Replacement::enters_with_counters_and_ability`]).
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    EntersWithCountersAndAbility(CounterKind, &'static Amount, GrantIx),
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
    /// The ability's [`body`](crate::Ability::body) happens instead: of a draw
    /// ([`Replacement::draws`]), a destruction ([`Replacement::if_destroyed`]) or the loss of the
    /// game ([`Replacement::IF_YOU_WOULD_LOSE`]).
    Instead,
    /// [`Rewrite::Instead`] of a draw that the player who would draw may decline: "you may
    /// instead search your library for a card" ([`Replacement::may_replace_draws`]).
    MayInstead,
    /// Dredge N ([`Replacement::dredge`]): its owner may mill N cards instead of drawing, if
    /// their library has at least N, and the card returns from their graveyard to their
    /// hand. It works only from its owner's graveyard and is optional, so it is a choice even
    /// when it is the only replacement of the draw.
    Dredge(u8),
    /// Its controller chooses a value of this kind as it enters, which the permanent
    /// remembers ([`Replacement::choose_as_enters`]). With a filter, the kind is a card name
    /// and only the names of cards the filter accepts are offered
    /// ([`Replacement::choose_name_as_enters_among`]), or the kind is a card type or a creature
    /// type and only those the filter names are ([`Replacement::creature_type_from`]). So it is of a
    /// color or a basic land type ([`Replacement::choose_as_enters_among`]).
    Choose(ChosenKind, Option<&'static Filter>),
    /// An opponent its controller picks chooses a value of this kind as it enters, which the
    /// permanent remembers as for [`Rewrite::Choose`]
    /// ([`Replacement::choose_by_opponent_as_enters`]).
    ChooseByOpponent(ChosenKind),
    /// Its controller secretly chooses an opponent as it enters
    /// ([`Replacement::CHOOSE_OPPONENT_SECRETLY`]).
    ChooseOpponentSecretly,
    /// "You and an opponent each choose a card name" as it enters, each among the names of cards
    /// `among` accepts. Its controller picks the opponent, who is no target, and then both choose,
    /// the active player first ([CR 101.4]): "If multiple players would make choices and/or take
    /// actions at the same time, the active player (the player whose turn it is) makes any choices
    /// required". The second may choose the same name. The permanent remembers both names, and
    /// [`crate::Named::Chosen`] reads both.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    ChooseNamesWithOpponent { among: Filter },
    /// Multiplies the replaced number by N, whatever it counts (damage dealt, tokens created or
    /// counters placed): "twice that many" or "double that damage" is 2.
    Multiply(u8),
    /// Adds N to the replaced number (cards drawn, tokens created, counters placed or damage
    /// dealt): "that many plus one" is 1 (Hardened Scales, Chatterfang), "that much damage
    /// plus 2" is 2 (Torbran, Thane of Red Fell).
    Plus(u8),
    /// "Instead you and that player each draw a card", for an instruction to draw two or more cards
    /// ([`Replacement::splits_opponent_draws`]). An instruction to draw one card is left alone.
    SplitOpponentDraw,
    /// The draw still happens, but takes the bottom card of the library
    /// ([`Replacement::draws_from_bottom`]). It competes with no other replacement of the draw:
    /// it says only where a card that is drawn comes from.
    DrawFromBottom,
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
    /// "Instead flip two coins and ignore one", of each coin
    /// ([`Replacement::flips_two_ignoring_one`]).
    FlipTwoIgnoreOne,
    /// The controller of the permanent with the ability scries N, then the event happens
    /// ([`Replaced::Explore`], [`Replacement::scries_before_exploring`]).
    ScryFirst(u8),
    /// The permanent explores, then explores again, in place of the one time
    /// ([`Replaced::Explore`], [`Replacement::explores_twice`]).
    ExploreTwice,
    /// The controller of the permanent with the ability draws N cards, then the event happens
    /// ([`Replaced::Connive`], [`Replacement::draws_before_conniving`]).
    DrawFirst(u8),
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
    /// "You may have this enter as a copy of any [permanent the filter accepts] on the battlefield,
    /// except it has [the abilities of the exception at `except`] if that permanent doesn't have
    /// [`unless`]" ([`Replacement::enter_as_copy_gaining`]).
    EnterAsCopyGaining {
        of: &'static Filter,
        except: ExceptIx,
        unless: CounterKeyword,
    },
    /// "Enter as the chosen copy with that many extra counters"
    /// ([`Replacement::enter_as_copy_with_counters`]).
    EnterAsCopyWithCounters {
        of: &'static Filter,
        kind: CounterKind,
        count: &'static Amount,
    },
    /// "Enter as the chosen copy with the same counters as the copied permanent"
    /// ([`Replacement::enter_as_copy_with_its_counters`]).
    EnterAsCopyWithCopiedCounters {
        of: &'static Filter,
        except: Option<ExceptIx>,
    },
    /// "You may have this enter as a copy of [an object the filter accepts] in [`zone`]. If you do, it
    /// gains [`keywords`] until end of turn" ([`Replacement::enter_as_copy_then_gain`]).
    EnterAsCopyThenGain {
        of: &'static Filter,
        zone: Zone,
        keywords: Keywords,
    },
    /// Optionally exile two matching graveyard cards, copy one and enter with extra counters equal
    /// to the other's power ([`Replacement::copy_one_exile_pair`]).
    CopyOneExilePair { filter: &'static Filter },
    /// "As this enters, it becomes your choice of [forms]": its controller chooses one of these
    /// exceptions of the face, each a power, a toughness and keywords
    /// ([`Replacement::enters_as_form`]).
    EntersAsForm(&'static [ExceptIx]),
    /// "As this enters, flip a coin": it enters as the first of these exceptions of the face if the
    /// coin comes up heads, and as the second if it comes up tails
    /// ([`Replacement::enters_as_flipped_form`]).
    EntersAsFlippedForm(&'static [ExceptIx; 2]),
    /// "As this enters, choose a [permanent the filter accepts] you control it could be attached
    /// to. If you do, it enters attached to that permanent"
    /// ([`Replacement::enters_attached_to_chosen`]).
    EntersAttachedToChosen(&'static Filter),
    /// "As this is turned face up, you may attach it to a [permanent the filter accepts]"
    /// ([`Replacement::turned_face_up_attached`]).
    MayAttachTo(&'static Filter),
    /// Gives an entering permanent its prepared designation (see CR 723.3a).
    EntersPrepared,
    /// "As this permanent enters, note your life total."
    NoteLifeTotal,
    /// "As this permanent enters, pay any amount of life" ([`Replacement::pay_life_as_enters`]). The
    /// permanent remembers what was paid ([`crate::PaidAmount::EntryLifePaid`]).
    PayLifeAsEnters,
    /// "As this enters, you lose this much life" ([`Replacement::loses_life_as_enters`]). It
    /// isn't a trigger. The amount is a fixed number or the controller's life total.
    LoseLifeAsEnters(&'static Amount),
    /// Transform and set your life total, then lose if this permanent failed to transform.
    TransformAndSetLifeOrLose(u8),
    /// Replace that gain with the same amount of life loss for its recipient.
    LoseThatMuchLife,
    /// The player gains no life instead ([`Replacement::gains_no_life`]).
    GainNoLife,
    /// Gain that much life instead of the life that would be lost
    /// ([`Replacement::GAINS_LIFE_FROM_RADIATION`]).
    GainThatMuchLife,
    /// Replace that gain with drawing as many cards ([`Replacement::draws_instead_of_gaining`]).
    DrawInstead,
    /// Exile this source first, then set the affected player's life total to the given amount: their
    /// starting life total (Exquisite Archangel) or a fixed number (The Golden Throne).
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
    /// Prevent all the damage and remove that many counters of this kind, even with none left.
    PreventAndRemoveUpTo(CounterKind),
    /// "For each 1 damage, if it has such a counter, remove one and prevent that 1 damage": damage
    /// beyond the counters is dealt. Sources that deal damage at the same time share the counters,
    /// which come off once all of it has been replaced (see CR 510.2). Damage that can't be
    /// prevented is dealt and removes them all the same (see CR 615.12). Rock Hydra.
    PreventOnePerCounterRemoved(CounterKind),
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
    /// "Prevent that damage and exile that many cards from the top of your library" ([CR 615.5]):
    /// as [`Rewrite::PreventAndMill`], but the controller of the permanent with the ability exiles
    /// the cards instead. Damage that can't be prevented is dealt, and the cards are exiled all
    /// the same ([CR 615.12]). Gloom Surgeon.
    ///
    /// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    PreventAndExileTop,
    /// [`Replacement::prevents_damage_and_exiles_from_graveyard`].
    PreventAndExileFromGraveyard,
    /// [`Replacement::damage_exiles_from_graveyard_or_loses`].
    ExileGraveyardOrLose,
    /// "Prevent that damage. You gain life equal to the damage prevented this way", "you" being the
    /// controller of the permanent with the ability ([`Replacement::prevents_damage_to_gain_life`]).
    /// As with [`Rewrite::PreventAndAddCounters`], the life is gained immediately after the damage
    /// would have been dealt (see CR 615.5), once for all the damage dealt at that time. Damage
    /// that can't be prevented is dealt, and gains no life, as none of it was "prevented this way".
    PreventAndGainLife,
    /// "Prevent that damage. Put a [kind] counter on that creature for each 1 damage prevented
    /// this way": on the permanent that would be dealt the damage, not the one with the ability
    /// ([`Replacement::prevents_damage_for_counters_on_damaged`]). When and for which damage is as
    /// [`Rewrite::PreventAndGainLife`] says.
    PreventAndAddCountersToDamaged(CounterKind),
    /// "Prevent that damage. Create a [token] for each 1 damage prevented this way", under the
    /// control of the controller of the permanent with the ability
    /// ([`Replacement::prevents_damage_for_tokens`]). When and for which damage is as
    /// [`Rewrite::PreventAndGainLife`] says.
    PreventAndCreateTokens(AddedToken),
    /// "Instead exile that spell and you may play that card without paying its mana cost"
    /// ([`Replaced::CounteredByYou`]). The controller of the permanent with the ability is offered
    /// the card at once, while what would have countered the spell is still resolving, whatever the
    /// card's timing. A card not played stays in exile.
    ExileAndMayPlayFree,
    /// Prevents all of the damage ([`Replaced::Damage`]) that the permanent with the ability would
    /// deal to a player, and its controller and that player each draw half that many cards,
    /// rounded down ([`Replacement::prevents_damage_and_both_draw_half`]). As with
    /// [`Rewrite::PreventAndMill`], the cards are drawn immediately after the damage would have
    /// been dealt (see CR 615.5), and also for damage that can't be prevented (see CR 615.12).
    PreventAndBothDrawHalf,
    /// Prevents all of the damage ([`Replaced::DamageToThis`]), and the controller of the source that
    /// would deal it draws that many cards
    /// ([`Replacement::prevents_damage_and_source_controller_draws`]). As with
    /// [`Rewrite::PreventAndMill`], the cards are drawn immediately after the damage would have been
    /// dealt (see CR 615.5). They are as many as the damage "prevented this way", so damage that
    /// can't be prevented is dealt and draws none.
    PreventAndSourceControllerDraws,
    /// "Prevent this damage and have the controller choose an opponent to gain control": all of the
    /// damage ([`Replaced::DamageToThis`]) is prevented, and the controller of the permanent chooses
    /// an opponent, who gains control of it for the rest of the game
    /// ([`Replacement::prevents_damage_and_gives_to_opponent`]). Damage that several sources deal at
    /// the same time is one event and gives it away once. Damage that can't be prevented is dealt,
    /// and the permanent changes hands all the same (see CR 615.12).
    PreventAndGiveToOpponent,
    /// Regenerates the permanent instead of its destruction, with no shield made or used up, so it
    /// does so every time ([`Replacement::regenerates_if_destroyed`]).
    Regenerate,
    /// The player who would be dealt the damage ([`Replaced::Damage`]) mills that many cards
    /// instead. It prevents nothing, so it applies to damage that can't be prevented too.
    InsteadDamagedPlayerMills,
    /// [`Rewrite::InsteadDamagedPlayerMills`], and that many of these counters go on the permanent
    /// with the ability, which would deal the damage
    /// ([`Replacement::damage_to_player_for_counters_and_mill`]).
    CountersOnThisAndDamagedPlayerMills(CounterKind),
    /// The controller of the permanent that would be dealt the damage ([`Replaced::DamageToThis`])
    /// sacrifices that many permanents instead ([`Replacement::damage_to_this_sacrifices`]).
    InsteadSacrificePermanents,
    /// The damage ([`Replaced::DamageToThis`]) is dealt, and the damage already marked on the
    /// permanent is removed ([`Replacement::DAMAGE_HEALS_PRIOR`]).
    DealAndClearPriorDamage,
    /// Leaves one of the loyalty counters ([`Replaced::AllLoyaltyFromDamage`]). All the damage is
    /// still dealt.
    LeaveOneLoyalty,
    /// Prevents N of the damage ([`Replaced::Damage`]) each time a source would deal some
    /// ([`Replacement::prevents_some_damage`]).
    Prevent(u8),
    /// [`Rewrite::Prevent`] of an amount counted each time ([`Replacement::prevents_counted_damage`]).
    PreventCounted(&'static Amount),
    /// [`Rewrite::PreventCounted`] of all the combat damage that one source deals at one time,
    /// whatever it is dealt to ([`Replacement::prevents_counted_damage_of_each_source`]).
    PreventCountedPerSource(&'static Amount),
    /// [`Rewrite::PreventCounted`] of damage to players, if the controller of the permanent with
    /// the ability chooses to ([`Replacement::may_prevent_counted_damage`]).
    MayPreventCounted(&'static Amount),
    /// Prevent damage from each matching source to each matching recipient in excess of this
    /// amount ([`Replacement::prevents_all_but`]).
    PreventAllBut(u8),
    /// "If a source would deal that much damage or less, prevent that damage"
    /// ([`Replacement::prevents_damage_up_to`]).
    PreventAllIfAtMost(u8),
    /// "If a source would deal more than that much damage, it deals that much instead"
    /// ([`Replacement::limits_damage_to`]).
    AtMost(u8),
    /// "It deals that damage to its controller instead" ([`Replacement::redirects_damage_to_source_controller`]).
    DealtToSourceController,
    /// "Prevent that damage if its source and the creature share a color"
    /// ([`Replacement::prevents_damage_sharing_color`]).
    PreventAllIfSharesColor,
    /// "Prevent half that damage, rounded up" ([CR 615.1]): of the damage as it is when this is
    /// applied ([CR 616.1]), so doubling it first and halving it first differ. Damage that can't
    /// be prevented is dealt in full. Gisela, Blade of Goldnight.
    ///
    /// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    PreventHalfRoundedUp,
    /// Halves the replaced number of counters ([`Replaced::Counters`]), rounded down: "half that
    /// many of each of those kinds of counters ... rounded down". One counter becomes none.
    /// Of damage ([`Replacement::halves_damage_matching`]), 1 becomes none too. That prevents
    /// nothing, so it halves damage that can't be prevented.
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
    /// nothing. The engine reads [`Objects::AttachedTo`] and [`Objects::This`]. A resolved
    /// [`crate::Effect::ReplaceDamage`] also has a target or a chosen permanent dealt it, among
    /// others the damage to the permanent with the ability: "all damage that would be dealt to
    /// it this turn is dealt to target creature instead" (Karona's Zealot).
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    DealtTo(Objects),
    /// Deals the damage to that permanent's controller instead ([CR 614.9]), of a static ability about
    /// the damage to a permanent: "All damage that would be dealt to enchanted creature is dealt to
    /// its controller instead." The player is the permanent's controller as the damage would be dealt.
    /// The source stays the same, combat damage stays combat damage, and damage that can't be
    /// prevented is redirected too. Treacherous Link.
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    DealtToItsController,
    /// Deals only the next `amount` damage to `to` instead ([CR 614.9]), of a resolved
    /// [`crate::Effect::ReplaceDamage`]: "The next 2 damage that a source of your choice would
    /// deal to you and/or permanents you control this turn is dealt to any target instead." The
    /// same source deals it, and deals any damage beyond the amount as it would have. With
    /// `choose_source` the controller chooses that source as the effect begins, among those
    /// [`DamageMatch::source`] accepts. While damage can't be dealt to `to`, all of it is dealt as
    /// it would have been. [`DamageMatch::to`] is you and permanents of yours, the permanent with
    /// the ability ([`Objects::This`]): "The next 1 damage that would be dealt to this creature this
    /// turn is dealt to target creature instead." It may be a target too, any player's permanent
    /// ([`Objects::Target`]) or a player ([`Recipients::target`]), or the enchanted creature. Harm's Way, Zealous Inquisitor, Carom, Vassal's Duty, Ward of Piety.
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    RedirectNext {
        amount: RedirectedAmount,
        to: Recipients,
        choose_source: bool,
    },
    /// Deals all the damage of the next event to `to` instead ([CR 614.9]), however much it is, of a
    /// resolved [`crate::Effect::ReplaceDamage`] that lasts this turn: "The next time damage would be
    /// dealt to this creature and/or you this turn, that damage is dealt to any target instead."
    /// Damage that several sources deal at the same time is one event, and all of it is dealt to
    /// `to`. With `choose_source` the controller chooses the source as the effect begins, among
    /// those [`DamageMatch::source`] accepts. The same source deals the damage. While damage can't
    /// be dealt to `to`, nothing happens and the effect waits. Glarecaster, Beacon of Destiny.
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    RedirectNextEvent { to: Recipients, choose_source: bool },
    /// Deals all of the damage to `to` instead ([CR 614.9]), of a resolved
    /// [`crate::Effect::ReplaceDamage`] that lasts this turn. The controller chooses the
    /// source as the effect begins. The same source deals the damage. Once `to` has left or is
    /// no creature, planeswalker, or battle, the effect does nothing. `to` is another target or the permanent with the ability
    /// ([`Objects::This`]). Kor Dirge, Oracle's Attendants.
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    RedirectAllFrom { to: Objects },
    /// "The next time an instant or sorcery spell would deal damage to you this turn, that spell
    /// deals that damage to its controller instead" ([CR 614.9]), of a resolved
    /// [`crate::Effect::ReplaceDamage`]: deals all the damage of one event to the controller of its
    /// source. Nobody chooses the source: the first that [`DamageMatch::source`] accepts uses the
    /// effect up ([`crate::effect::build::redirect_next_spell_to_its_controller`]). Aegis of Honor.
    /// With `choose_source` the controller chooses it as the effect begins: "The next time a source of
    /// your choice would deal damage this turn, that damage is dealt to its controller instead", of
    /// damage to anything, all that the source deals at one time
    /// ([`crate::effect::build::redirect_next_from_chosen_source_to_its_controller`]). Reflect Damage.
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    RedirectNextToController { choose_source: bool },
    /// "The next time that source would deal damage to you this turn, instead it deals that much damage
    /// to you and this deals that much damage to its controller", of a resolved
    /// [`crate::Effect::ReplaceDamage`] about damage to you
    /// ([`crate::effect::build::next_damage_to_you_also_to_its_controller`]). The controller of the
    /// effect chooses the source as it begins ([CR 609.7a]). It prevents nothing, so it applies to
    /// damage that can't be prevented too. "That much" is the amount as this is applied, in the order
    /// that the player chooses ([CR 616.1]): a prevention applied afterwards makes only the damage to
    /// that player smaller. The spell or permanent that began the effect is the source of the second
    /// damage, which is dealt at the same time without the stack. Eye for an Eye.
    ///
    /// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    AlsoDealtToController,
    /// "For each 1 damage that would be dealt to you, remove a counter from this instead", of a
    /// resolved [`crate::Effect::ReplaceDamage`] that an ability of a permanent starts
    /// ([`crate::effect::build::remove_counters_instead_of_damage_to_you`]). It prevents nothing, so it
    /// applies to damage that can't be prevented too. All of the damage is replaced also where the
    /// permanent has fewer counters, or none, or has left the battlefield. Soul Echo.
    RemoveCountersInstead(CounterKind),
    /// "If damage would be dealt to any creature, you may have that damage dealt to you instead"
    /// ([CR 614.9]), of a resolved [`crate::Effect::ReplaceDamage`] about permanents of a kind
    /// ([`crate::effect::build::may_take_damage_to_creatures`]). The player who controlled the spell
    /// or ability is asked once for each permanent that an event would deal damage to, about all of
    /// that damage. Blood of the Martyr.
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    MayBeDealtToYou,
    /// "If any source would deal 1 or more damage ..., it deals [n] damage ... instead", of a
    /// resolved [`crate::Effect::ReplaceDamage`]. It makes the damage this much, whether it was
    /// more or less. Damage of 0 is never dealt ([CR 120.8]), so it stays none
    /// ([`crate::effect::build::set_all_damage`]). Equal Treatment.
    ///
    /// [CR 120.8]: https://yawgatog.com/resources/magic-rules/#R1208
    SetDamage(u8),
    /// "The next time [a creature] would deal combat damage this turn, it deals double that damage
    /// instead", of a resolved [`crate::Effect::ReplaceDamage`]: multiplies all the damage that
    /// each permanent of `by` deals at one time, to however many recipients, and is then used up
    /// ([`crate::effect::build::multiply_next_combat_damage`]). Impulsive Maneuvers.
    ///
    /// By [`Objects::Those`], it is the damage of the source that
    /// [`crate::ChoiceEffect::ChooseSource`] chose, which may be a spell or an object that has left: "the
    /// next time that source would deal damage this turn, it deals double that damage instead".
    /// Desperate Gambit.
    MultiplyNext { times: u8, by: Objects },
    /// Destroys the permanent that would be dealt the damage instead, the first time it would be
    /// dealt some, of a resolved [`crate::Effect::ReplaceDamage`] about one target
    /// ([`crate::effect::build::destroy_instead_of_next_damage`]).
    DestroyInsteadOnce,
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
    /// counters once, and [`EntryAction::RemoveAllCounters`] for each counter removed.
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
    /// "You may instead choose a [permanent the filter accepts] other than [this] and create that
    /// many tokens that are copies of [it]", for the first tokens of each of your own turns
    /// ([`Replacement::first_tokens_as_chosen_copies`]).
    FirstTokensAsChosenCopies(&'static Filter),
    /// The object is revealed and shuffled into its owner's library instead
    /// ([`Replacement::this_shuffled_instead`]). It is revealed only from a zone where its
    /// owner alone could see it ([CR 701.20a]): "To reveal a card, show that card to all
    /// players for a brief time." Its owner shuffles once after the move, however many cards
    /// of one move went there this way.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    RevealAndShuffleIntoLibrary,
    /// "Put it on the bottom of its owner's library instead"
    /// ([`Replacement::THIS_DIES_TO_LIBRARY_BOTTOM`]).
    ToLibraryBottom,
    /// The permanent returns to its owner's hand, where every player sees it and nobody can play that
    /// very card until its owner's next turn ([`Replacement::THIS_DIES_TO_HAND_UNPLAYABLE`]).
    ToHandRevealedUnplayable,
    /// "You may skip that step instead. If you do, you gain [n] life." of [`Replaced::BeginStep`],
    /// as the next step begins (see CR 614.10b, [`Replacement::may_skip_draw_step`]).
    MaySkipStepForLife(u8),
    /// "You may put it on top of its owner's library instead"
    /// ([`Replacement::THIS_PUT_INTO_GRAVEYARD_MAY_TOP`]). Of several that one move puts there, the
    /// owner chooses the order and doesn't reveal it (see CR 401.4).
    MayToLibraryTop,
    /// The object is revealed and put on the bottom of its owner's library instead
    /// ([`Replacement::put_on_bottom`]). Of several that one move puts there, the owner chooses
    /// the order and doesn't reveal it ([CR 401.4]).
    ///
    /// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
    RevealAndPutOnBottom,
    /// That player may reveal the discarded card and put it on top of their library instead of
    /// the proposed destination ([`Replacement::DISCARDED_TO_LIBRARY_TOP`]).
    MayRevealToLibraryTop,
    /// Offer a top-of-library destination for discards caused by an effect
    /// ([`Replacement::EFFECT_DISCARD_TO_LIBRARY_TOP`]). The card is not revealed, and a
    /// discard that pays a cost is not offered it.
    EffectDiscardToTop,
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
    /// "Roll one extra planar die and ignore one result" ([`Replacement::extra_planar_die`]). It
    /// rewrites planar dice alone, which no supported format rolls (see CR 901.3), never
    /// ordinary dice.
    ExtraPlanarDie,
    /// Face the choice one more time ([`Replacement::faces_villainous_choice_again`]).
    AdditionalVillainousChoice,
    /// Make one extra copy per copy event and allow new targets on that copy
    /// ([`Replacement::copies_spell_again`]).
    ExtraSpellCopy,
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
    /// "Choose [one of these cards]": its controller chooses one, which takes the place of the one
    /// chosen before ([`Replaced::ThisAttaches`]). An ability of the same permanent copies "the last
    /// chosen card" ([`crate::Modification::CopyEntryChoice`]). With none there, nothing is chosen,
    /// and the one chosen before stays the last. Dinosaur Headdress.
    ChooseCard(Objects),
    /// "As this enters, choose a card type shared among [this many] exiled cards used to craft it"
    /// ([`Replacement::choose_shared_card_type_as_enters`]).
    ChooseSharedCardType(u8),
    /// "Choose that many distinct keywords as this enters": "As Rick enters, choose two
    /// abilities from among first strike, vigilance, and lifelink."
    /// ([`Replacement::choose_keywords_as_enters`], see [CR 614.12a]). Each of `among` is one
    /// keyword, and `count`, one or two, is fewer than they are.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    ChooseKeywords {
        among: &'static [Keywords],
        count: u8,
    },
    /// Creates that many of this token beside the tokens an effect would create
    /// ([`Replacement::plus_token_each`]).
    PlusTokenEach(AddedToken),
    /// Creates that many of each of these tokens instead of the tokens of the replaced subtypes
    /// ([`Replaced::TokensOfSubtypes`]).
    ReplaceWithTokens(&'static [AddedToken]),
    /// It enters with one counter of the kind its controller chooses among these
    /// ([`Replacement::enters_with_choice_of_counters`]).
    EntersWithChoiceOfCounters(&'static [CounterKind]),
    /// Takes N from the counters put or the damage dealt, to none at the least ("that many minus
    /// one", "that much damage minus 1": [`Replacement::deals_less`]).
    Minus(u8),
    /// Puts that many of these counters on it instead ([`Replacement::damage_as_counters`]).
    AsCounters(CounterKind),
    /// Puts that many of these counters on the permanent with the ability instead
    /// ([`Replacement::damage_as_counters_on_this`]).
    AsCountersOnThis(CounterKind),
    /// Searches the top N cards of the library instead ([`Replacement::searches_top`]).
    SearchTop(u8),
    /// This permanent enters with one counter for each of `count` distinct kinds chosen from
    /// `kinds` by its controller ([`Replacement::enters_with_counter_choice`]).
    EntersWithCounterChoice {
        kinds: &'static [CounterKind],
        count: u8,
    },
    /// [`Rewrite::PreventAndRemoveUpTo`], and the controller of the permanent creates that many of
    /// this token, however few counters there were ([`Replacement::prevents_damage_for_removal_and_tokens`]).
    PreventRemoveAndCreateTokens(CounterKind, AddedToken),
    /// While this permanent has a `remove` counter, prevent all the damage, remove that many of
    /// them, or all there are, then give each player as many `give` counters as were removed
    /// ([`Replacement::prevents_damage_giving_each_player`]).
    PreventRemoveAndDistribute {
        remove: CounterKind,
        give: CounterKind,
    },
    /// Enter with one of each counter kind present on the specified source
    /// ([`Replacement::others_enter_with_each_counter_kind_on`]).
    WithEachCounterKindOn(Objects),
    /// "As [an object] enters, it becomes a 7/7 Dinosaur creature in addition to its other types":
    /// the permanent has these changes as it enters and for as long as it stays on the battlefield
    /// ([CR 614.1c], [`Replacement::enter_modified`]). It is never there without them, so what asks
    /// about a creature entering sees one. A later copy of the permanent does not have them.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    EnterModified(&'static [crate::Modification]),
    /// Its owner shuffles the object into their library instead
    /// ([`Replacement::shuffled_entering_from_exile`]). Each owner shuffles once, however many
    /// objects of one move go there this way. Nothing is revealed for it, as every player saw the
    /// object in exile or on the stack.
    ShuffleIntoLibrary,
    /// "Prevent that damage and that creature's owner shuffles it into their library"
    /// ([`Replacement::prevents_damage_to_shuffle`]). The permanent is shuffled away once all the
    /// damage dealt at the same time has been dealt (see CR 615.5), also where the damage can't be
    /// prevented ([CR 615.12]): "any additional effects they have will take place."
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    PreventAndShuffleIntoLibrary,
    /// Before you planeswalk, put one of the top two planar cards on the bottom and keep one on
    /// top (CR 701.31a, CR 901.3).
    OrderPlanarTopTwo,
}
