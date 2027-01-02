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
use crate::effect::DieAdjustmentPayment;
use crate::effect::Objects;
use crate::effect::Players;
use crate::effect::Recipients;
use crate::effect::ReplacementRoll;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::AbilityIx;
use crate::index::ExceptIx;
use crate::index::GrantIx;

pub mod damage_docs;
pub mod entry_docs;
pub mod other_docs;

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
    /// [Rules](other_docs#exilelinked).
    ExileLinked,
    /// [Rules](other_docs#exilethentrigger).
    ExileThenTrigger(AbilityIx),
    /// [Rules](other_docs#exileuntilnextendstep).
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
    /// [Rules](entry_docs#enterstappedunlessyoucontrol).
    EntersTappedUnlessYouControl(u8, &'static Filter),
    /// "If this land would enter, instead sacrifice each other permanent named [this] you
    /// control, then put this land onto the battlefield" (Sheltered Valley): each permanent its
    /// controller controls that the filter accepts is sacrificed before it enters. Nothing is asked
    /// and nothing is paid, so it enters also where there is none, and where one of them can't be
    /// sacrificed.
    SacrificeAllFirst(&'static Filter),
    /// [Rules](entry_docs#entersunless).
    EntersUnless {
        cost: &'static CostPart,
        may: bool,
    },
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
    /// Its controller rolls a die with this many sides twice, one roll after the other, as it
    /// enters: its base power becomes the first result and its base toughness the second
    /// ([`Replacement::enters_with_rolled_base_pt`]).
    EnterWithRolledBasePt {
        sides: u8,
    },
    /// [Rules](entry_docs#enterswithcountersas).
    EntersWithCountersAs(CounterKind, &'static Amount, Subtype),
    /// [Rules](entry_docs#enterswithcountersand).
    EntersWithCountersAnd(CounterKind, &'static Amount, Keywords),
    /// [Rules](entry_docs#enterswithcountersandability).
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
    /// [`Replacement::loses_counters_instead_of_untapping`].
    RemoveAllCountersInsteadOfUntapping(CounterKind),
    /// [Rules](damage_docs#instead).
    Instead,
    /// [`Rewrite::Instead`] of a draw that the player who would draw may decline: "you may
    /// instead search your library for a card" ([`Replacement::may_replace_draws`]).
    MayInstead,
    /// [Rules](other_docs#dredge).
    Dredge(u8),
    /// [Rules](entry_docs#choose).
    Choose(ChosenKind, Option<&'static Filter>),
    /// [Rules](entry_docs#choosebyopponent).
    ChooseByOpponent(ChosenKind),
    /// Its controller secretly chooses an opponent as it enters
    /// ([`Replacement::CHOOSE_OPPONENT_SECRETLY`]).
    ChooseOpponentSecretly,
    /// [Rules](entry_docs#choosenameswithopponent).
    ChooseNamesWithOpponent {
        among: Filter,
    },
    /// Multiplies the replaced number by N, whatever it counts (damage dealt, tokens created or
    /// counters placed): "twice that many" or "double that damage" is 2.
    Multiply(u8),
    /// [Rules](other_docs#plus).
    Plus(u8),
    /// "Instead you and that player each draw a card", for an instruction to draw two or more cards
    /// ([`Replacement::splits_opponent_draws`]). An instruction to draw one card is left alone.
    SplitOpponentDraw,
    /// [Rules](other_docs#drawfrombottom).
    DrawFromBottom,
    /// [Rules](other_docs#onethenchangerule).
    OneThenChangeRule,
    /// [Rules](other_docs#plustoken).
    PlusToken(AddedToken),
    /// [Rules](other_docs#plustokento).
    PlusTokenTo(crate::Types, AddedToken),
    /// [Rules](other_docs#maycreateinstead).
    MayCreateInstead(&'static [AddedToken]),
    /// [Rules](other_docs#createinstead).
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
    /// [Rules](other_docs#atleast).
    AtLeast(&'static Amount),
    /// [Rules](entry_docs#enterascopy).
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
    /// [Rules](entry_docs#enterascopywithcounter).
    EnterAsCopyWithCounter {
        of: &'static Filter,
        counter: CounterKind,
        if_copied: &'static Filter,
    },
    /// [Rules](entry_docs#enterascopygaining).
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
    CopyOneExilePair {
        filter: &'static Filter,
    },
    /// [Rules](entry_docs#entersasform).
    EntersAsForm(&'static [ExceptIx]),
    /// [Rules](entry_docs#entersasflippedform).
    EntersAsFlippedForm(&'static [ExceptIx; 2]),
    /// [Rules](entry_docs#entersattachedtochosen).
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
    /// "As this creature enters, pay any amount of life. The amount you pay can't be more than
    /// [amount]" ([`Replacement::pay_life_as_enters_up_to`]): [`Rewrite::PayLifeAsEnters`] with a
    /// most, counted before the permanent enters.
    PayLifeAsEntersUpTo(&'static Amount),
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
    /// [Rules](damage_docs#preventandaddcounters).
    PreventAndAddCounters(CounterKind),
    /// [Rules](damage_docs#preventandputcounter).
    PreventAndPutCounter(CounterKind),
    /// While this permanent has a counter of this kind, prevent all the damage and remove that many,
    /// or all there are. The reflexive ability at this index, if any, carries the number removed.
    PreventAndRemoveCounters(CounterKind, Option<AbilityIx>),
    /// Prevent all the damage and remove that many counters of this kind, even with none left.
    PreventAndRemoveUpTo(CounterKind),
    /// [Rules](damage_docs#preventonepercounterremoved).
    PreventOnePerCounterRemoved(CounterKind),
    /// [Rules](damage_docs#preventandremoveonecounter).
    PreventAndRemoveOneCounter(CounterKind),
    /// [`Rewrite::PreventAndRemoveOneCounter`] of a permanent that need not have such a counter: it
    /// prevents the damage with none left to remove. (Unbreathing Horde)
    PreventAlwaysAndRemoveOneCounter(CounterKind),
    /// [Rules](damage_docs#preventandtrigger).
    PreventAndTrigger(AbilityIx),
    /// [Rules](damage_docs#preventandmill).
    PreventAndMill(Players),
    /// [`Rewrite::PreventAndMill`] with `times` as many cards as there was damage
    /// ([`Replacement::prevents_damage_to_mill_times`]).
    PreventAndMillTimes {
        players: Players,
        times: u8,
    },
    /// [Rules](damage_docs#preventandexiletop).
    PreventAndExileTop,
    /// [`Replacement::prevents_damage_and_exiles_from_graveyard`].
    PreventAndExileFromGraveyard,
    /// [`Replacement::damage_exiles_from_graveyard_or_loses`].
    ExileGraveyardOrLose,
    /// [Rules](damage_docs#preventandgainlife).
    PreventAndGainLife,
    /// [Rules](damage_docs#preventandaddcounterstodamaged).
    PreventAndAddCountersToDamaged(CounterKind),
    /// [Rules](damage_docs#preventandcreatetokens).
    PreventAndCreateTokens(AddedToken),
    /// [Rules](damage_docs#exileandmayplayfree).
    ExileAndMayPlayFree,
    /// [Rules](damage_docs#preventandbothdrawhalf).
    PreventAndBothDrawHalf,
    /// [Rules](damage_docs#preventandsourcecontrollerdraws).
    PreventAndSourceControllerDraws,
    /// [Rules](damage_docs#preventandgivetoopponent).
    PreventAndGiveToOpponent,
    /// Regenerates the permanent instead of its destruction, with no shield made or used up, so it
    /// does so every time ([`Replacement::regenerates_if_destroyed`]).
    Regenerate,
    /// The player who would be dealt the damage ([`Replaced::Damage`]) mills that many cards
    /// instead. It prevents nothing, so it applies to damage that can't be prevented too.
    InsteadDamagedPlayerMills,
    InsteadDamagedPlayerExiles,
    /// [Rules](damage_docs#countersonthisanddamagedplayermills).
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
    /// [Rules](damage_docs#preventhalfroundedup).
    PreventHalfRoundedUp,
    /// [Rules](damage_docs#halveroundeddown).
    HalveRoundedDown,
    /// [Rules](entry_docs#enterascopyof).
    EnterAsCopyOf(Objects),
    /// Keeps the damage from reducing a life total below this ([`Replacement::damage_life_floor`]).
    DamageLifeFloor(u8),
    /// [Rules](damage_docs#dealtto).
    DealtTo(Objects),
    /// [Rules](damage_docs#dealttoitscontroller).
    DealtToItsController,
    /// [Rules](damage_docs#redirectnext).
    RedirectNext {
        amount: RedirectedAmount,
        to: Recipients,
        choose_source: bool,
    },
    /// [Rules](damage_docs#redirectnextevent).
    RedirectNextEvent {
        to: Recipients,
        choose_source: bool,
    },
    /// [Rules](damage_docs#redirectallfrom).
    RedirectAllFrom {
        to: Objects,
    },
    /// [Rules](damage_docs#redirectnexttocontroller).
    RedirectNextToController {
        choose_source: bool,
    },
    RedirectAllToController,
    DealtToPlayer(Players),
    /// [Rules](damage_docs#alsodealttocontroller).
    AlsoDealtToController,
    /// [Rules](damage_docs#removecountersinstead).
    RemoveCountersInstead(CounterKind),
    /// [Rules](damage_docs#maybedealttoyou).
    MayBeDealtToYou,
    /// [Rules](damage_docs#setdamage).
    SetDamage(u8),
    /// [Rules](damage_docs#multiplynext).
    MultiplyNext {
        times: u8,
        by: Objects,
    },
    /// [Rules](damage_docs#destroyinsteadonce).
    DestroyInsteadOnce,
    /// [Rules](entry_docs#madness).
    Madness,
    /// [Rules](entry_docs#sunburst).
    Sunburst,
    /// [Rules](entry_docs#compleated).
    Compleated,
    /// [Rules](other_docs#foreach).
    ForEach {
        action: EntryAction,
        per: u8,
        filter: &'static Filter,
    },
    /// Tribute N ([`Replacement::tribute`]): an opponent its controller chooses may have it
    /// enter with N additional +1/+1 counters.
    Tribute(u8),
    /// [Rules](other_docs#maycreatecopiesof).
    MayCreateCopiesOf(Objects),
    /// [Rules](other_docs#firsttokensaschosencopies).
    FirstTokensAsChosenCopies(&'static Filter),
    /// [Rules](other_docs#revealandshuffleintolibrary).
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
    /// [Rules](other_docs#maytolibrarytop).
    MayToLibraryTop,
    /// [Rules](other_docs#revealandputonbottom).
    RevealAndPutOnBottom,
    /// That player may reveal the discarded card and put it on top of their library instead of
    /// the proposed destination ([`Replacement::DISCARDED_TO_LIBRARY_TOP`]).
    MayRevealToLibraryTop,
    /// [Rules](other_docs#effectdiscardtotop).
    EffectDiscardToTop,
    /// [Rules](other_docs#mayaddcounter).
    MayAddCounter {
        kind: CounterKind,
        otherwise: Keywords,
    },
    /// [Rules](other_docs#becomesday).
    BecomesDay,
    /// [Rules](other_docs#lookathand).
    LookAtHand(Players),
    /// [Rules](other_docs#namefromhands).
    NameFromHands(Players, &'static Filter),
    /// Choose a permanent before entry (see CR 614.12a). [`Objects::ChosenPermanent`]
    /// names it unless the choice was declined or impossible (see CR 607.2d).
    ChoosePermanent {
        among: &'static Filter,
        optional: bool,
    },
    /// Exchange text boxes with a chosen permanent ([`Replacement::exchange_rules_text_as_enters`]).
    ExchangeRulesTextWithChosen(&'static Filter),
    /// [Rules](other_docs#putcounteroncontrolled).
    PutCounterOnControlled {
        among: &'static Filter,
        kind: CounterKind,
    },
    /// [Rules](other_docs#also).
    Also,
    /// Roll an additional die and ignore the lowest roll ([`Replacement::roll_die_advantage`]).
    ExtraDieIgnoreLowest,
    /// Roll an additional die, and the player whose effect it is chooses one of the rolls to
    /// ignore ([`Replacement::extra_die_you_ignore`]).
    ExtraDieChooseIgnored,
    /// The player who rolled may pay to raise or lower a result by 1
    /// ([`Replacement::adjusts_die`]).
    AdjustDie {
        payment: DieAdjustmentPayment,
        /// "Do this only once each turn."
        once_each_turn: bool,
    },
    /// The player who rolled may pay this much generic mana, once each turn, to roll any of the
    /// dice again ([`Replacement::rerolls_dice_once_each_turn`]).
    PaidRerollOnce(u8),
    /// The player who rolled dice with this many sides may exchange one result with the base power
    /// or the base toughness of the permanent ([`Replacement::exchanges_die_with_base_pt`]).
    ExchangeDieWithBasePt {
        sides: u8,
    },
    /// [Rules](other_docs#extraplanardie).
    ExtraPlanarDie,
    /// Face the choice one more time ([`Replacement::faces_villainous_choice_again`]).
    AdditionalVillainousChoice,
    /// Make one extra copy per copy event and allow new targets on that copy
    /// ([`Replacement::copies_spell_again`]).
    ExtraSpellCopy,
    /// [Rules](other_docs#attachtochosenplayer).
    AttachToChosenPlayer,
    /// [Rules](other_docs#becomecopyof).
    BecomeCopyOf {
        of: Objects,
        except: ExceptIx,
    },
    /// Choose a number in `min..=max` at random as this enters (see CR 614.1c), stored as
    /// [`ChosenKind::Number`] with no player decision.
    ChooseRandomNumber {
        min: u32,
        max: u32,
    },
    /// [Rules](entry_docs#choosecard).
    ChooseCard(Objects),
    /// "As this enters, choose a card type shared among [this many] exiled cards used to craft it"
    /// ([`Replacement::choose_shared_card_type_as_enters`]).
    ChooseSharedCardType(u8),
    /// [Rules](entry_docs#choosekeywords).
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
    /// [Rules](damage_docs#preventremoveanddistribute).
    PreventRemoveAndDistribute {
        remove: CounterKind,
        give: CounterKind,
    },
    /// Enter with one of each counter kind present on the specified source
    /// ([`Replacement::others_enter_with_each_counter_kind_on`]).
    WithEachCounterKindOn(Objects),
    /// [Rules](entry_docs#entermodified).
    EnterModified(&'static [crate::Modification]),
    /// [Rules](other_docs#shuffleintolibrary).
    ShuffleIntoLibrary,
    /// [Rules](damage_docs#preventandshuffleintolibrary).
    PreventAndShuffleIntoLibrary,
    /// Before you planeswalk, put one of the top two planar cards on the bottom and keep one on
    /// top (CR 701.31a, CR 901.3).
    OrderPlanarTopTwo,
    /// "For each creature card exiled this way, this creature enters with a +2/+0, +1/+1, or +0/+2
    /// counter on it": this many counters, each of a kind its controller chooses from `kinds`, the
    /// same kind as often as they like ([`Replacement::enters_with_chosen_counters`]). They choose
    /// once the cost to enter is paid.
    EntersWithChosenCounters {
        kinds: &'static [CounterKind],
        count: &'static Amount,
    },
    /// "Instead puts that land onto the battlefield then sacrifices a land of their choice": the
    /// player who put it there sacrifices a permanent this filter accepts, once for each permanent
    /// put ([`Replacement::entering_costs_sacrifice`]).
    ThenSacrifice(&'static Filter),
}

impl Rewrite {
    /// Whether this replacement lets the permanent carrying it enter as a copy of another object,
    /// so its characteristics as it enters are unknown until that choice is made.
    /// [`Self::EnterAsCopyOf`] is excluded because it replaces another entry, not the card's own.
    pub fn enters_as_copy(&self) -> bool {
        matches!(
            self,
            Self::EnterAsCopy { .. }
                | Self::EnterAsCopyWithCounter { .. }
                | Self::EnterAsCopyGaining { .. }
                | Self::EnterAsCopyThenGain { .. }
                | Self::EnterAsCopyWithCounters { .. }
                | Self::CopyOneExilePair { .. }
                | Self::EnterAsCopyWithCopiedCounters { .. }
        )
    }
}
