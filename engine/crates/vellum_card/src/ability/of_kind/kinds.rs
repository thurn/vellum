//! The data that only one kind of ability has ([`OfKind`]).

#[cfg(doc)]
use crate::ability::Ability;
use crate::continuous::{LayerSpec, ManaChange, Replacement};
use crate::effect::Amount;
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::mana::ManaRestriction;
use crate::trigger::Trigger;
use crate::{Supertypes, Types};

/// What only one kind of ability has ([`Ability`]'s `of_kind`).
#[derive(Clone, Copy, Debug)]
pub(in crate::ability) enum OfKind {
    None,
    /// Activated abilities: the cycling keyword, including typecycling.
    Cycling,
    /// Activated abilities: saddle, station or crew, whose costs alone do not say which
    /// keyword they are ([`Ability::saddle`], [`Ability::station`], [`Ability::crew`]).
    Keyword(super::super::mounts::ActivatedKeyword),
    /// Activated abilities: how much generic mana their cost is reduced by.
    CostLessBy(&'static Amount),
    /// Activated abilities: mana their cost is reduced by on a condition
    /// ([`Ability::costs_less_mana_if`]).
    CostLessIf(&'static super::ActivationReduction),
    /// Activated abilities: the generic mana their cost is reduced by if a target is one the
    /// filter accepts ([`Ability::costs_less_if_targets`]), or with the flag, if all are
    /// ([`Ability::costs_less_if_all_targets`]).
    CostLessIfTarget(u8, &'static Filter, bool),
    /// A Channel ability, with its optional reduction.
    Channel(Option<&'static Amount>),
    /// Triggered abilities: what they trigger on.
    Trigger(&'static Trigger),
    /// Static abilities: the continuous effect they generate on the battlefield.
    Layer(&'static LayerSpec),
    /// Static abilities: permission to cast this card while searching its owner's library.
    CastWhileSearching,
    /// Static abilities: the escape permission whose cost is on the face.
    Escape,
    /// Static abilities: mana cannot be spent on this spell's total cost.
    CantSpendMana,
    /// Static abilities: only mana that permanents of these card types (and supertypes, if any)
    /// produced may be spent to cast this spell ([`Ability::spend_only_mana_from`],
    /// [`Ability::spend_only_mana_from_basic_lands`]).
    SpendOnlyManaFrom(Types, Supertypes),
    /// Activated abilities: only mana of the color chosen for the permanent may be spent to
    /// activate it ([`Ability::spend_only_mana_of_chosen_color`]).
    SpendOnlyChosenColor,
    /// Activated abilities: the number of activations each turn that
    /// [`crate::Limit::EachTurnUpToAmount`] allows ([`Ability::activate_no_more_times_than`]).
    ActivationLimit(&'static Amount),
    /// Static abilities: permission to cast this card from the named zone.
    CastSelfFrom(Zone),
    /// Static abilities another object is granted: "you may cast this card from your graveyard
    /// by [cost] in addition to paying its other costs"
    /// ([`Ability::cast_this_from_graveyard_paying`]).
    CastThisFromGraveyard(&'static [crate::cost::CostPart]),
    /// Static abilities of a land card: "you may play this card from [zone]"
    /// ([`Ability::play_self_from`]).
    PlaySelfFrom(Zone),
    /// Static abilities: the affinity keyword, whose rule change is the ability's own
    /// ([`Ability::affinity`]).
    Affinity,
    /// Static abilities: the undaunted keyword, whose rule change reduces the spell's cost by
    /// {1} for each opponent ([`Ability::undaunted`]).
    Undaunted,
    /// Companion, a keyword ability that works outside the game: what every card of its
    /// owner's starting deck must be ([`Ability::companion`]).
    Companion(&'static super::super::companion::DeckCondition),
    /// Companion with a condition on the starting deck as a whole
    /// ([`Ability::companion_rule`]).
    CompanionRule(&'static super::super::companion::DeckRule),
    /// Static abilities: a line that works only during a draft ([`Ability::drafting`]).
    Drafting(&'static super::super::drafting::Drafting),
    /// An action from an opening hand ([`Ability::opening_hand`],
    /// [`Ability::any_time_you_could_mulligan`]). Its action is the ability's body and its condition
    /// the ability's condition, so that what reads or changes an ability's effect and condition
    /// reads or changes these.
    OpeningHand(HandAction),
    /// Static abilities: once during each of its controller's turns, permission to cast a
    /// spell the filter accepts from their graveyard ([`Ability::cast_from_graveyard_each_turn`]),
    /// and how the permanent the spell becomes enters, if it says so.
    CastFromGraveyard(&'static Filter, Option<super::each_turn::Entering>),
    /// The same with a cost beside the spell's other costs, or with the spell exiled afterwards
    /// ([`Ability::cast_from_graveyard_each_turn_paying`]), or for only some of the cards there
    /// ([`Ability::cast_from_graveyard_each_turn_among`]), or for a land too and in every graveyard
    /// ([`Ability::play_from_graveyards_each_turn_among`]), or for a land or a spell of those cards
    /// ([`Ability::play_one_from_graveyard_each_turn_among`]).
    CastFromGraveyardPaying(super::each_turn::OnTerms),
    /// Static abilities: during each of its controller's turns, permission to play a land and
    /// cast a spell of each permanent type from their graveyard
    /// ([`Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`]).
    PlayFromGraveyardEachType,
    /// Static abilities: once during each of its controller's turns, permission to play a land or
    /// cast a spell the filter accepts from their graveyard
    /// ([`Ability::play_from_graveyard_each_turn`]), and which lands, or whether the card may
    /// instead be one they own from outside the game.
    PlayFromGraveyard(super::super::graveyard_play::PlayedFrom),
    /// Static abilities: "bands with other [creatures `filter` accepts]"
    /// ([`Ability::bands_with_other`]).
    BandsWithOther(&'static Filter),
    /// Static abilities: toxic N, with its N ([`Ability::toxic`]).
    Toxic(u8),
    /// Static abilities on the stack: split second ([`Ability::split_second`]).
    SplitSecond,
    /// Replacement abilities: what they replace and how.
    Replacement(&'static Replacement),
    /// Permanent mana-changing abilities ([`Ability::mana_change`]).
    ManaChange(&'static ManaChange),
    /// Mana abilities. First, "Activate only if you control a [permanent this filter
    /// accepts]" ([CR 602.5]): "A player can't begin to activate an ability that's
    /// prohibited from being activated." Second, what the mana it makes may be spent on
    /// ([`Ability::spent_only`]).
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    Mana(Option<&'static Filter>, Option<&'static ManaRestriction>),
    /// Activated abilities from the hand that are special actions and don't use the stack:
    /// plot, foretell and suspend ([CR 116.2](https://yawgatog.com/resources/magic-rules/#R1162)):
    /// "There are twelve special actions".
    SpecialAction,
    /// "Splice onto [spells the filter accepts] [cost]", a static ability that works from the
    /// hand ([CR 702.47a](https://yawgatog.com/resources/magic-rules/#R70247a)): "Splice is a
    /// static ability that functions while a card is in your hand."
    Splice(&'static Filter),
    /// Rebound ([CR 702.88a](https://yawgatog.com/resources/magic-rules/#R70288a)): "If this
    /// spell was cast from your hand, instead of putting it into your graveyard as it resolves,
    /// exile it". A triggered ability whose trigger is always
    /// [`super::super::keywords::REBOUND_TRIGGER`] ([`Ability::rebound`]).
    Rebound,
    /// Echo's upkeep ability ([CR 702.30a](https://yawgatog.com/resources/magic-rules/#R70230a)):
    /// "At the beginning of your upkeep, if this permanent came under your control since the
    /// beginning of your last upkeep, sacrifice it unless you pay [cost]."
    Echo,
    /// Recover's ability in a graveyard
    /// ([CR 702.59a](https://yawgatog.com/resources/magic-rules/#R70259a)): "When a creature is
    /// put into your graveyard from the battlefield, you may pay [cost]." A triggered ability
    /// whose trigger is always [`super::super::keywords::RECOVER_TRIGGER`] ([`Ability::recover`]).
    Recover,
    /// Unearth's delayed ability
    /// ([CR 702.84a](https://yawgatog.com/resources/magic-rules/#R70284a)): "Exile it at the
    /// beginning of the next end step." A triggered ability whose trigger is always
    /// [`super::super::keywords::UNEARTH_EXILE_TRIGGER`] ([`Ability::unearth_exile`]).
    UnearthExile,
    /// Static abilities: permission to cast this card from the named zone using one of its
    /// casting options, as disturb and retrace say from a graveyard.
    CastSelfUsing(Zone, crate::cost::OptionKind),
    /// Static abilities: the counters on this object stay on it as it moves to any zone but these
    /// ([`Ability::retain_counters_except`]).
    KeepsCounters(ZoneSet),
    /// A keyword that lets a card be one of two commanders, which works in no zone of a game
    /// of two players ([`Ability::commander_keyword`]).
    Commander(super::super::commander::CommanderKeyword),
    /// "A deck can have any number of cards named [this]" ([`Ability::ANY_NUMBER_IN_DECK`]).
    AnyNumberInDeck,
    /// "A deck can have up to [n] cards named [this]" ([`Ability::up_to_in_deck`]).
    UpToInDeck(u8),
    /// "Remove this card from your deck before playing if you're not playing for ante."
    /// ([`Ability::ONLY_FOR_ANTE`]).
    OnlyForAnte,
    /// "As you create your deck, circle [n] of the colors below." ([`Ability::deck_colors`]).
    DeckColors(u8),
    /// Activated abilities: one of reconfigure's two abilities ([`Ability::reconfigure_attach`]
    /// and [`Ability::reconfigure_unattach`]), which no rule calls an equip ability.
    Reconfigure,
    /// Static abilities: daybound ([`Ability::daybound`]).
    Daybound,
    /// Static abilities: nightbound ([`Ability::nightbound`]).
    Nightbound,
    /// Activated abilities: craft ([`Ability::craft`]), as Tithing Blade's and Jade
    /// Seedstones'.
    Craft,
    /// Static abilities: start your engines! ([`Ability::start_your_engines`]).
    StartYourEngines,
    /// Static abilities: "you may exert this creature as it attacks", with the face's linked
    /// "when you do" ability, if any ([`Ability::exert`]).
    Exert(Option<crate::AbilityIx>),
    /// Firebending's triggered ability ([`Ability::firebending`]), whose trigger is always
    /// [`Trigger::ATTACKS`] and whose effect adds the mana.
    Firebending,
}

/// When a player may take the action of an ability that works in an opening hand.
#[derive(Clone, Copy, Debug)]
pub(in crate::ability) enum HandAction {
    /// Once every player has kept a hand ([`Ability::opening_hand`]).
    AfterMulligans,
    /// As the player would declare whether they take a mulligan
    /// ([`Ability::any_time_you_could_mulligan`]).
    InsteadOfMulligan,
}
