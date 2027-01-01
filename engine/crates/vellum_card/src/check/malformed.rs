//! [`Malformed`]: what the definition check refuses. `says` has what its build failure
//! says of each.

// Named only by the rustdoc links below.
#[cfg(doc)]
use crate::{
    ability::Ability,
    continuous::{MODIFY_PARTS, Modification},
    definition::Face,
    effect::{Amount, Condition, Effect, Objects, Players},
    filter::Filter,
};

mod says;

/// What is wrong with a definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Malformed {
    /// Anchor words without the one choice among them as the permanent enters, that choice
    /// without two or more words, or an anchored ability whose word the face does not list
    /// ([`crate::Face::anchors`], [`crate::ChosenKind::Anchor`], [`crate::Ability::anchored`]).
    Anchors,
    /// A library search restriction cannot be satisfied by this search instruction.
    SearchRestriction,
    /// A [`crate::Recipients::PlayersWho`] outside an [`Effect::DealDamage`], the one
    /// instruction that reads its condition.
    PlayersWho,
    /// An [`Amount::DividedBy`] has a zero divisor.
    ZeroDivisor,
    /// An [`CounterEffect::AddCountersUpTo`], [`CounterEffect::AddCountersBy`], [`CounterEffect::AddCountersToBoth`], [`CounterEffect::AddCounterKinds`],
    /// [`CounterEffect::EntersWithAdditional`] or [`Effect::ReturnTransformed`] that gives no counters, or an [`CounterEffect::AddCounterOfChoice`]
    /// of fewer than two kinds, which is no choice.
    NoCounters,
    /// An [`DamageInstruction::PreventDamage`] to the permanents of a filter that means something only a
    /// resolving spell or ability has ([`Filter::needs_a_resolution`]): the filter is read
    /// each time damage would be dealt, after that spell or ability has left the stack.
    ShieldFilter,
    /// A single-faced card or meld component defines a different number of faces.
    ExpectedOneFace,
    /// A card with an alternate set of printed characteristics lacks exactly two faces.
    ExpectedTwoFaces,
    /// A split card with fuse must define its combined spell after its printed halves.
    ExpectedFusedFace,
    /// A definition of the shape [`crate::definition::Shape::Room`] without its four faces.
    ExpectedDoors,
    /// A [`crate::TriggerEvent::UnlocksDoor`] on a card that is no Room, or of another object
    /// than the one that has the ability.
    Doors,
    /// A face's generated use does not agree with its definition.
    FaceUse,
    /// [`Objects::Target`] or [`Players::Target`] of a target its ability does not have, or
    /// of the other kind: an object where the ability targets a player, or a player where it
    /// targets an object ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)).
    Target,
    /// [`Players::ThatPlayer`] outside an [`Effect::ForEachPlayer`] and the body (not the
    /// condition) of a replacement of draws or an event that names a player: no player the
    /// instruction can refer to. In a mana-value casting prohibition it refers to the caster.
    ThatPlayer,
    /// An [`Effect::ForEachPlayer`] that only has each player discard or sacrifice of their
    /// choice: a later player would choose after an earlier one's cards had moved. Or an
    /// [`Effect::ForEachObject`] that only has each object deal damage: the damage would not be
    /// dealt at once.
    OneAtATime,
    /// [`Objects::Each`] outside an [`Effect::ForEachObject`]: no object it can refer to.
    Each,
    /// [`Players::DefendingPlayer`] outside a triggered ability on one creature's attack or
    /// block ("Whenever this creature attacks", "Whenever a Sliver you control attacks"), which
    /// records the player that creature attacks, and outside the condition of a static ability
    /// about this creature's own attack ("can't be blocked as long as ..."), its power or
    /// toughness while it attacks, and a bonus it gives itself while it attacks.
    DefendingPlayer,
    /// [`Condition::Paid`] of a kind of cost its face has no [`crate::CastingOption`] for
    /// (including [`crate::CastingKind::SecondKicker`] without two kicker options), a face
    /// with more than two [`crate::CastingOption::Kicker`] entries, or [`PaidAmount::TimesKicked`]
    /// on a face without [`crate::CastingOption::Multikicker`], or madness's discard
    /// ([`crate::Ability::madness`]) on a face without [`crate::CastingOption::Madness`] or
    /// outside the hand.
    Paid,
    /// [`Modification::Grant`] of an ability past the end of its face's [`Face::grants`].
    Grant,
    /// [`Modification::LoseAbility`] of an ability past the end of its face's abilities, or
    /// said by anything but a static ability of the permanent about itself: the index names
    /// an ability of the face it is printed on. Or [`Modification::LoseThisAbility`] anywhere but in
    /// the effect of an activated ability on its own permanent.
    Lost,
    /// [`Modification::SetName`] outside a static ability with no condition that affects its
    /// own permanent or the one it is attached to, or [`Modification::ControlBy`] outside a
    /// resolving effect.
    NameOrControl,
    /// [`Modification::CopyEntryChoice`] outside a static ability with no condition that affects
    /// what its permanent is attached to.
    EntryChoice,
    /// [`Modification::FullTextOfGraveyardTop`] anywhere but alone in a static ability with no
    /// condition that affects its own permanent, of cards that a filter of printed types accepts,
    /// and with a copy exception that only gives abilities.
    FullText,
    /// [`Modification::ReadColorWordsAsChosen`] anywhere but alone in a static ability with no
    /// condition that affects every permanent.
    ColorWordsAsChosen,
    /// A battlefield entry under the control of players that may be several ("each player",
    /// "each other player"): a permanent has one controller. [`crate::PutOnto::under`] reads
    /// [`crate::Players::EachOpponent`] as "an opponent", whom the controller chooses.
    Under,
    /// A continuous effect that does nothing: no modification, or a
    /// [`Modification::DefinePt`] of neither power nor toughness.
    NoModification,
    /// [`Modification::GrantOthers`] of a face that doesn't grant its other abilities, or
    /// outside a resolving effect.
    GrantOthers,
    /// [`Modification::MultiplyPt`] outside a resolving effect, by other than 2 or 3, or of neither
    /// power nor toughness.
    MultiplyPt,
    /// [`crate::TargetSpec::different`] where no two targets can be compared by the quality.
    Different,
    /// [`crate::TargetSpec::exactly_x`] on anything but the own target of a spell, of
    /// an activated ability whose cost has {X} or a part paid with X objects, or of "When this
    /// enters".
    ExactlyX,
    /// An [`crate::Ability::x_from_cost`] whose cost does not say what settles X, or a cost that
    /// says it of an ability without it.
    XFromCost,
    /// [`crate::TargetSpec::if_paid`] or [`crate::TargetSpec::unless_paid`] on the target of an
    /// ability that is not a spell's, or both on one target.
    PaidTarget,
    /// A resolving continuous effect of more parts than [`MODIFY_PARTS`].
    Parts,
    /// An [`Effect::CreateCopies`], an [`Effect::BecomeCopy`], an [`Effect::CopySpell`] or an enter-as-a-copy
    /// replacement naming a copy exception its face does not list ([`Face::excepts`]), or an
    /// exception giving an ability the face does not list in [`Face::grants`].
    Copy,
    /// [`crate::ManaGain::Choice`] or [`crate::ManaGain::Product`] outside a mana ability, whose activator
    /// chooses the kind
    /// ([CR 605.1a](https://yawgatog.com/resources/magic-rules/#R6051a)). Other effects use
    /// [`crate::ManaGain::OfKind`] or ask on resolution with [`crate::ManaGain::InAnyCombination`].
    AddMana,
    /// [`TurnEffect::EndTurn`] or [`CombatEffect::EndCombatPhase`](crate::CombatEffect::EndCombatPhase)
    /// in a replacement ability, where no spell or ability is resolving.
    EndTurn,
    /// [`TurnEffect::RestartGame`] or [`Effect::Subgame`] outside a spell or nonmana ability.
    NewGame,
    /// [`Effect::CounterInto`] a zone other than exile, the top of its owner's library or its
    /// owner's hand, which
    /// are the places the engine puts a countered spell instead of its owner's graveyard.
    Countered,
    /// [`Effect::Delay`] of an ability its face does not have, or of one that is not a
    /// delayed triggered ability ([`crate::Trigger::next`]): nothing would wait for it. Or
    /// one carrying a set named by what is in it ([`Objects::All`] and the like), where it
    /// carries one object. Or [`Effect::Reflexive`] of an ability that is not written with
    /// [`crate::Trigger::REFLEXIVE`], or an [`Effect::Delay`] of one that is. Or
    /// [`Effect::GrantTrigger`] of an ability whose trigger states no duration
    /// ([`crate::Trigger::until`]) and is not for "that player's next [step]", which an
    /// [`Effect::Delay`] may not name. Or an [`Effect::Delay`] with a duration other than
    /// "this turn" on the carried object. Or an exert
    /// ability ([`crate::Ability::exert`]) linked to one not written with
    /// [`crate::Trigger::REFLEXIVE`], or a [`crate::Rider::Triggers`] or
    /// [`crate::Rider::WheneverCast`] that names one.
    Delayed,
    /// [`Amount::ThatMany`] in a triggered ability before any instruction has run, where it
    /// is always 0: the number the ability's event carries is [`Amount::Carried`].
    UncountedThatMany,
    /// [`crate::Condition::WonFlip`], or its negation, asked after an instruction other than
    /// the flip: it would read what that instruction did.
    StaleFlip,
    /// [`Objects::Granter`] in an ability that is not activated, or beside what its cost took
    /// ([`Objects::Paid`]): the engine keeps one object as an ability is activated.
    Granter,
    /// [`Objects::Creator`] in an ability that is not a static one: only a token's
    /// characteristic-defining ability names what created the token.
    Creator,
    /// Targets compared with each other in a way the rules do not read:
    /// [`crate::TargetSpec::sharing`] of anything but [`crate::Quality::CreatureType`] of a
    /// fixed number of permanents, [`crate::TargetSpec::sharing_no_creature_type`] of any number of
    /// permanents but two, or [`crate::TargetSpec::total_at_most`] of a fixed number
    /// of targets, of players or spells, or of an amount not known as the targets are chosen.
    /// Or [`crate::TargetSpec::sharing_card_type_with`] between anything but one required
    /// permanent and one before it, or [`crate::Filter::SharesCardTypeWith`] in a target's
    /// filter, which nothing gives the card types to compare with.
    TargetsTogether,
    /// A batched trigger must listen for a supported zone change with a plural subject, for
    /// counters put or for damage dealt to players.
    BatchedTrigger,
    /// "Whenever you tap one or more untapped ..." ([`crate::TriggerEvent::Taps`], batched) of an
    /// ability that may trigger more than once each turn.
    BatchedTaps,
    /// "For the first time each turn" ([`crate::Ability::first_time_each_turn`]) on a trigger
    /// that is not about the ability's own object or a player's life gain or loss
    /// ([`crate::Ability::records_first_time`]).
    FirstTime,
    /// [`Condition::FirstCountersThisTurn`] anywhere but as the whole intervening "if" of a
    /// counters-put trigger ([`crate::TriggerEvent::CountersPut`]), or of anything but the
    /// permanent the counters were put on ([`Objects::TriggeredOn`]).
    FirstCounters,
    /// [`Condition::FirstTimeTappedThisTurn`] anywhere but as the whole intervening "if" of a
    /// trigger about each permanent that becomes tapped ([`crate::TriggerEvent::BecomesTapped`]),
    /// or of anything but that permanent ([`Objects::TriggeredOn`]).
    FirstTap,
    /// [`Condition::EnteredOrCastFromYour`] or [`Condition::EnteredUncast`] anywhere but as the whole intervening "if" of an
    /// enters trigger ([`crate::TriggerEvent::Enters`]) that is not about "one or more".
    EnteredOrCast,
    /// [`Condition::ChoseOtherRingBearer`] anywhere but as the whole intervening "if" of a
    /// "whenever the Ring tempts you" trigger ([`crate::TriggerEvent::RingTempts`]).
    OtherRingBearer,
    /// [`CounterEffect::PutOneOfEachTriggeredCounterKind`] in any ability but one that triggers on "one
    /// or more" counters put on a permanent ([`crate::TriggerEvent::CountersPut`], batched).
    TriggeredCounterKinds,
    /// [`Condition::PutCounterThisTurn`] of counters other than lore counters, or of anything
    /// but [`Objects::This`]: who put any other counter is not kept.
    PutCounter,
    /// "Do this only once each turn" ([`crate::Ability::do_only_once_each_turn`]) on an
    /// ability whose effect offers no choice to take or decline (no `Effect::May`,
    /// `Effect::MayPay` or `Effect::MayPayAnyCounters`).
    DoOnceWithoutChoice,
    /// An act trigger ([`crate::TriggerEvent::Acts`]) whose set mixes a player's acts, a
    /// permanent's acts and day and night changing, holds [`crate::Act::Expend`] or none, or
    /// names a player for day and night changing, which nobody does.
    Acts,
    /// "When you cycle this card" ([`crate::Trigger::CYCLED`]) of an ability that does not work
    /// where the card then is, which would never trigger ([CR 702.29c]): "These abilities trigger
    /// from whatever zone the card winds up in after it's cycled."
    ///
    /// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
    CycledThis,
    /// An expend trigger ([`crate::ManaEvent::Expends`]) whose threshold is 0: expend N
    /// requires N of 1 or more.
    Expends,
    /// A trigger on being dealt N or more damage ([`crate::TriggerEvent::IsDealtDamageAtLeast`])
    /// whose N is 0: a source that would deal 0 damage deals none (see CR 120.8).
    DealtAtLeast,
    /// [`crate::TriggerEvent::AttacksWith`] names its creature by a filter only to say "attacks
    /// alone" (exalted's "a creature you control attacks alone"): no printed card counts other
    /// attackers beside a creature it names by filter.
    AttacksWithFilter,
    /// [`Amount::Carried`] or [`Objects::Carried`] in an ability that carries nothing: one that no
    /// effect made and whose trigger leaves it none.
    Carried,
    /// [`Amount::SpellsCastBefore`] outside a triggered ability of a spell being cast, the
    /// ability that keeps it as it triggers, or [`PaidAmount::TimesReplicated`] outside a "when you
    /// cast this spell" one.
    CastBefore,
    /// An [`Amount::Tally`](crate::Amount::Tally) the kernel does not keep: a tally kept as
    /// yes or no ([`crate::Tally::is_flag`]) used as a number, or compared with anything but 0
    /// or 1, of a span it is not kept for ([`crate::Tally::kept_for`]), or
    /// of the permanents a filter accepts, where the filter reads more than a permanent as it enters.
    Tally,
    /// [`Objects::TriggeredOn`] in an ability that is not triggered: no event was about anything.
    TriggeredOn,
    /// An instruction that moves [`Objects::TriggeredOn`] in an ability that triggers on "a
    /// creature dies" or "leaves the battlefield": the permanent has left the battlefield, so nothing would move. The card it
    /// became is [`Objects::TriggeredOnIn`].
    Departed,
    /// [`Effect::Choose`] with a prompt that is not a pick of one object, which is the one
    /// choice the interpreter asks; or a hidden pick that is not optional, or not among the
    /// cards of a hand or library each player has ([`Objects::InZoneOf`]), the one kind of
    /// candidates whose filter determinization deals a hidden pick's card from.
    Chosen,
    /// [`Effect::ModifyByChoice`](crate::Effect::ModifyByChoice) with fewer than two choices,
    /// or one that does not give exactly one keyword.
    KeywordChoice,
    /// [`crate::ManaGain::InAnyCombination`](crate::ManaGain::InAnyCombination) of fewer
    /// than two colors: one color is [`crate::ManaGain::OfKind`](crate::ManaGain::OfKind).
    ManaCombination,
    /// Mana that pays for the abilities of sources of a chosen type
    /// ([`crate::AlsoPays::AbilitiesOfSources`]) whose filter reads the choice anywhere but as a
    /// direct part of a [`crate::Filter::All`].
    ChosenSource,
    /// [`Objects::InZoneOf`] a zone the players share: each has a library, a hand and a graveyard
    /// of their own, and no other ([CR 400.1](https://yawgatog.com/resources/magic-rules/#R4001)).
    ZoneOf,
    /// [`Effect::PermitCast`] on terms with both a condition and a status: a permission keeps the
    /// condition as its status, which holds one thing.
    Permitted,
    /// A cast offer names multiple players. Use [`Effect::ForEachPlayer`] to give each
    /// player a separate offer in turn order.
    CastPlayer,
    /// A mana-value limit requires a cast without paying its mana cost.
    CastLimit,
    /// The terms of an [`Effect::MayCast`] say something only a lasting permission can
    /// ([`Effect::PermitCast`]), such as "on a later turn".
    OfferTerms,
    /// A cast offer picks its cards by their mana value.
    CastLimitOnCard,
    /// Exiling or revealing from the top until a match only reads one library.
    ExilePlayer,
    /// [`Effect::Unless`] or [`Effect::CumulativeUpkeep`] with a cost the engine cannot take
    /// as an effect resolves. It can take mana alone, life alone, generic mana for an amount,
    /// the discard of one card from a hand, the sacrifice or tapping of one permanent, a choice
    /// between such discards and sacrifices, or waterbending ([`crate::Cost::waterbends`]).
    /// [`Effect::LoseLifeUnlessEach`] takes only the discard, the sacrifice or the choice.
    Cost,
    /// [`Effect::Unless`] of mana with {X} on a spell or ability with no {X} in its own cost,
    /// so that nobody announces a value for it.
    UnlessX,
    /// [`Effect::Dig`] of another player's library that does more than exile cards face down
    /// ([`crate::Taken::FaceDown`]), or one that exiles none of them, or does not put the rest
    /// on the bottom in a random order, or any order in your own library. Also one that exiles by card type and puts cards on
    /// top, one that takes a divided amount, and a [`crate::PutTo::BattlefieldOrHand`] that is
    /// not the one card of a [`crate::Taken::Choose`], and a [`crate::Choose::different`] that is
    /// not of power or name, or on a choice that is not of "up to" several.
    Dig,
    /// [`crate::Duration::UntilAnotherExiledWithThis`] on an instruction other than
    /// [`Effect::PermitCast`].
    UntilAnotherExiled,
    /// A [`crate::Governed::SpellCap`] the engine cannot count. The engine counts every spell
    /// a player cast this turn, those without a card type, such as nonartifact spells, and those
    /// with or without a subtype, so it can cap each of these at any number.
    SpellCap,
    /// A [`crate::TriggerEvent::CounterThreshold`] of no counters, which are never put, or one
    /// that [`crate::Trigger::counter_threshold`] did not make.
    CounterThreshold,
    /// A [`crate::Governed::BlockedBy`] that says nothing or says "can't be blocked": a
    /// minimum of fewer than two blockers, or a maximum of none.
    BlockedBy,
    /// A prohibition on casting from a zone or entering from one lacks a valid source zone
    /// or uses permissive timing.
    Rules,
    /// A [`crate::ModeCount`] that no wording renders or no casting can choose: a minimum of
    /// zero or above the maximum, a maximum above [`crate::ModePicks::MAX_PICKS`] or the number
    /// of modes (without "the same mode more than once"), or a range other than "one or both"
    /// (`{1, 2}` of two modes), "one or more" (`{1, n}` of `n` modes) and "up to X"
    /// ([`crate::ModeCount::up_to`] of `n` modes). Spree's count is its
    /// own ([`crate::Modal::spree`]), and so is a budget of pawprints
    /// ([`crate::ModeCount::pawprints`]), which each mode must weigh on and repeat within.
    ModeRange,
    /// An [`crate::Effect::ChooseValue`] whose `among` restricts something other than a card
    /// name, or a player by [`crate::Filter::Whose`], or restricts a card type by more than the types
    /// themselves.
    ChosenAmong,
    /// A [`crate::ChoiceEffect::ChooseSecretly`] of something other than one of two or more
    /// creature types, or a cost that reveals such a choice ([`crate::CostAction::RevealChoice`])
    /// or a secretly chosen opponent ([`crate::CostAction::RevealChosenOpponent`]) on a face with no ability that makes one.
    SecretChoice,
    /// A [`crate::ChoiceEffect::CreateOneOf`] of fewer than two tokens, or of two with the same
    /// name.
    TokenChoice,
    /// A [`crate::ChoiceEffect::ChooseUnchosenCardCopy`] of no name, of more than eight, or of one
    /// name twice.
    CopiedNames,
    /// [`crate::Duration::EndOfTheirNextTurn`] on an instruction other than an
    /// [`crate::Effect::PermitCast`] to one player: of the instructions, only that permission has
    /// a player for "their" to be. The trigger of an ability about a player has one too, and
    /// [`Malformed::Delayed`] is its error.
    TheirNextTurn,
    /// [`crate::Duration::UntilTheirNextTurn`] on an instruction other than an
    /// [`crate::Effect::ChangeRule`], or of players other than a target or "that player".
    UntilTheirNextTurn,
    /// [`crate::Duration::WhileMonarch`] on an instruction other than an
    /// [`crate::Effect::Modify`], or of players other than a target or "that player".
    WhileMonarch,
    /// [`crate::Duration::DuringTheirNextTurn`] on an instruction other than an
    /// [`crate::Effect::ChangeRule`] that says players can't cast spells, that they skip a step
    /// or a kind of phase, or that a creature the effect names or a targeted player's creatures
    /// attack if able.
    DuringTheirNextTurn,
    /// What an object was, asked after an instruction of the same effect moved it, where the
    /// interpreter keeps no such answer
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the effect uses
    /// the object's last known information." It keeps a moved target's controller, power,
    /// toughness, mana value and counters, and who controlled each of [`Objects::Those`].
    /// So this is [`Condition::Is`], [`Condition::EnteredThisTurn`] or [`Condition::Token`]
    /// of a target, the ability's source, what that is attached to or what it triggered on,
    /// once moved, and the controller, the owner or a number of any of those but a target.
    /// It is also a condition on a status that only a permanent has, tapped or attacking, asked
    /// of [`Objects::Those`] that have left the battlefield.
    LastKnown,
    /// A reference to the cards looked at without a preceding look in the effect.
    LookedAt,
    /// The power, toughness or counters of [`Objects::Those`] right after an instruction that
    /// sacrificed them. They are then cards in a graveyard, which have none of what the
    /// permanents had. [`Objects::Sacrificed`] keeps the numbers from before the sacrifice
    /// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).
    ReadsSacrificed,
    /// [`Objects::Sacrificed`] where no earlier instruction of the effect can sacrifice. It
    /// names nothing there: what a cost sacrificed is [`Objects::Paid`].
    NothingSacrificed,
    /// An effect on [`Objects::Everywhere`] cannot change a characteristic the kernel
    /// does not compute outside the battlefield. It can change types, colors or keywords,
    /// or grant escape or retrace in a graveyard.
    Everywhere,
    /// An off-battlefield self-static ability that changes something outside the supported
    /// card types, subtypes, colors, and base power and toughness.
    OffBattlefieldSelfStatic,
    /// [`Modification::Chosen`] with an unsupported kind: only a color, a creature type and a
    /// basic land type (each add or set) are supported.
    ChosenColor,
    /// An [`Ability::room`] that leads to a room its face lacks, or whose face is no dungeon.
    Room,
    /// A [`crate::Rewrite::EntersWithCounters`] of an amount other than a number, X, a
    /// number minus X, a count of the cards exiled with the permanent (those exiled to pay its spell's cost), or
    /// the mana value of the permanent returned to pay its spell's cost, which is all the
    /// engine reads as a permanent enters.
    EntersWith,
    /// A [`Filter::Stat`] that compares with an [`crate::StatValue::Amount`] where nothing
    /// evaluates that amount: "equal to" an amount works only as a cast trigger's subject
    /// (`Trigger::casts`), whose matcher evaluates it, and in what a search finds
    /// ([`crate::Effect::Search`]), and "greater than" an amount only in a
    /// rule that prohibits casting spells.
    StatValue(crate::StatValue),
    /// A filter that compares stats with two values other than a printed number, which its
    /// reader can't pass: it passes one evaluated number.
    TwoStatValues,
    /// A filter that reads a chosen value no reader passes it as: [`crate::Filter::Chosen`] of
    /// a player or a word, which is no characteristic, or more than one chosen value or one
    /// with another evaluated value ([`crate::Filter::stat_values`]), since a source remembers
    /// one chosen value and the filter's reader passes one number for X.
    ChosenValues,
    /// A [`Filter::Targets`] where no reader passes it the source, or of a `what` its
    /// evaluator does not read: it works only as a cast trigger's subject filter, a spell
    /// target's filter or the spells of a rule that changes spell costs.
    SpellTargets,
    /// An instruction that needs its ability's source object (`Effect::DealDamage`,
    /// `Effect::FlipCoin`, `Effect::flip_coins`, `Effect::ExileLinked`,
    /// `Effect::ExileUntilThisLeaves`, `Effect::Mutate`, or `Effect::PutOntoBattlefield` with `attacking` or `linked`) in an
    /// ability that has no source: a dungeon room (CR 309.4c) or a designation's ability. An
    /// emblem's ability may use only the first.
    NeedsSource,
    /// The condition to begin a cast needs a permanent, a payment or a resolution.
    CastCondition,
    /// A face with [`crate::Keywords::FLANKING`] that lists no [`Ability::flanking`], or one
    /// that lists the ability without the bit: "a creature without flanking" asks the bit,
    /// and the ability is what flanking does, so a face with flanking has both.
    Flanking,
    /// A continuous effect that adds [`crate::Keywords::FLANKING`] without granting an
    /// [`Ability::flanking`] of its face's [`Face::grants`], or grants that ability without
    /// adding the bit.
    FlankingGrant,
    /// A [`crate::Governed::GrantEvoke`] that is not for "you", whose cost has {X}, whose zone is
    /// neither a hand, a library nor exile, or whose face lists no [`Ability::evoke`] in its
    /// [`Face::grants`]: the permanent has that ability from there.
    GivenEvoke,
    /// A [`crate::Governed::GrantBlitzAtManaCost`] that is not for "you", or whose face lists no
    /// [`Ability::GIVEN_BLITZ_DRAW`] in its [`Face::grants`]: the permanent has that ability from there.
    GivenBlitz,
    /// An instruction that puts a decayed counter on a permanent, on a face whose
    /// [`Face::grants`] list no [`Ability::decayed`]: the counter gives the creature that
    /// triggered ability, which layer 6 grants from there.
    DecayedCounter,
    /// An instruction that puts an exalted counter on a permanent, on a face whose
    /// [`Face::grants`] list no [`Ability::exalted`]: the counter gives the permanent that
    /// triggered ability, which layer 6 grants from there.
    ExaltedCounter,
    /// A permanent that enters with more kinds of counter than
    /// [`crate::effect::MOST_ARRIVAL_COUNTERS`], or with one kind listed twice, or a
    /// [`crate::PutOnto::counters_if`] with no counters or no card type.
    ArrivalCounters,
    /// An [`DamageInstruction::PreventDamage`] whose `then` names no [`crate::Trigger::REFLEXIVE`] ability
    /// of the face, or that does more than prevent the next damage to you. Or a
    /// [`crate::Rewrite::MayPreventCounted`] of damage to anything but players.
    PreventionRider,
    /// An [`Effect::ForEachColor`] of anything but an [`Effect::Choose`] with
    /// [`crate::Purpose::ChooseOfColor`] among permanents and the counters put on it.
    ForEachColor,
    /// An [`Effect::OneOf`] of fewer than two instructions, or two of them in one ability.
    OneOf,
    /// An [`crate::Effect::CreateSizedTokens`] whose token has no [`Ability::sized_by_x`] on its
    /// one face: the size would make no token X/X.
    SizedToken,
    /// A vocabulary entry that is declared so that the tickets building its mechanism can
    /// work in parallel, but that no game carries out yet: the name of the entry. The
    /// mechanism's change removes the refusal.
    NotYet(&'static str),
    /// A [`crate::StackEffect::Ward`] outside an ability whose trigger is
    /// [`crate::TriggerEvent::BecomesTargetOfSpellOrAbility`], or with a cost the engine
    /// cannot ask for as it resolves. It can take {N}, N life, {N} and N life, the discard of
    /// one card, or the sacrifice of one or more permanents, with no X.
    WardCost,
    /// An [`Effect::MayPay`](crate::Effect::MayPay) whose cost the engine cannot offer as it
    /// resolves. It can take mana, N life alone or with mana, N cards exiled from the payer's
    /// graveyard alone or with mana, or N of a player's own counters with no mana.
    MayPayCost,
    /// A [`crate::StackEffect::ChangeTargets`] whose spell or ability is not one of its
    /// ability's targets on the stack, nor the spell whose casting it triggered on, nor the spell it
    /// is an ability of while it works only on the stack, or "change the
    /// target" of a target without [`crate::TargetSpec::single_target`].
    ChangeTargets,
    /// A [`crate::StackEffect::GainControl`] or [`crate::StackEffect::CounterThenMayCopy`] whose spell is not one of its ability's target
    /// spells.
    GainControlOfSpell,
    /// [`crate::Duration::WhileControlled`] or [`crate::Duration::WhileAttached`] on an
    /// instruction that affects no object whose controller or attachment it could follow: only
    /// [`Effect::Modify`] and [`Effect::ChangeText`] take them.
    WhileControlled,
    /// [`crate::Duration::WhileAffectedHas`] on an instruction other than [`Effect::Modify`] and
    /// [`Effect::ChangeRule`] of a rule that goads creatures or limits whom they attack or block,
    /// which affects no permanent whose counters it could follow.
    WhileAffectedHas,
    /// [`crate::Duration::WhileAffectedMatches`] on an instruction other than [`Effect::Modify`],
    /// or with a filter that asks anything but whether something is attached to the permanent.
    WhileAffectedMatches,
    /// An [`Effect::ReplaceNextDraw`] of each draw for a duration that follows an object or a
    /// phase, which a replacement of a player's draws does not.
    LastingDraws,
    /// [`crate::Duration::WhileAffectedTapped`] on an instruction other than an
    /// [`Effect::ChangeRule`] about permanents, which it could follow.
    WhileAffectedTapped,
    /// [`crate::Duration::UntilThisCardCastFromExile`] on an instruction other than an
    /// [`Effect::Modify`] that changes no controller.
    UntilCastFromExile,
    /// [`crate::Duration::ControllersNextCombat`] on an instruction other than an
    /// [`Effect::ChangeRule`] with [`crate::Governed::MustAttack`] of a target or of what the
    /// instruction before acted on.
    ControllersNextCombat,
    /// A [`crate::TriggerEvent::ReturnedByThis`] trigger that is not "when an exiled card enters
    /// under your control this way" ([`crate::Trigger::returned_by_this`]): it is delayed, with no
    /// duration, and about no card in particular.
    ReturnedByThis,
    /// [`crate::Duration::WhileAttachedToIt`] on an instruction other than a change of control
    /// ([`Effect::Modify`]) or an [`Effect::BecomeCopy`], or kept by other objects than
    /// [`crate::Objects::This`] and [`crate::Objects::Carried`].
    WhileAttachedToIt,
    /// [`crate::Duration::WhileTapped`] on an instruction other than an
    /// [`Effect::BecomeCopy`], or of other objects than a target.
    WhileTapped,
    /// An [`Effect::PutOntoAttached`] that names several cards other than those an instruction
    /// before chose, or has one attack.
    PutOntoAttached,
    /// [`crate::Duration::WhileSource`] on a spell's or a static ability's instruction, which
    /// has no permanent as its source to follow, or on an instruction other than
    /// [`Effect::Modify`], [`Effect::ChangeRule`] and [`Effect::PermitCast`]; or [`crate::Duration::EndOfCombat`] on
    /// [`Effect::PermitCast`].
    WhileSource,
    /// An [`crate::ManaGain::Kept`], [`crate::ManaGain::KeptInColors`] or
    /// [`crate::OneColorTerms::kept`] whose mana would last until
    /// anything but the end of the turn or of combat, or that is also restricted, or an
    /// [`crate::ManaGain::KeptRestricted`] whose mana would last until anything but the end of the
    /// turn.
    KeptMana,
    /// A face lists [`Ability::suspend`] without [`crate::SUSPEND_UPKEEP`] and
    /// [`crate::SUSPEND_CAST`] right after it, or one of those two without suspend before it.
    Suspend,
    /// A [`crate::KeywordEffect::Ante`] on a face without [`Ability::ONLY_FOR_ANTE`].
    Ante,
    /// An equip ability ([`Ability::equip_quality`]) whose target names more than one
    /// quality after "creature you control", or one other than a subtype, a choice of subtypes
    /// or a supertype: none its "Equip [quality]" line can say (see CR 702.6c).
    EquipQuality,
    /// A craft ability ([`Ability::craft`]) of another shape than the rules give it, or
    /// [`crate::CostPart::Materials`] in the cost of any other ability.
    Craft,
    /// A mana ability with a [`crate::mana::Kinds::IfExiledWithThis`] term whose product is not
    /// [`crate::Term::EACH_EXILED_COLOR`].
    EachExiledColor,
    /// An [`Effect::RollDie`] whose die has no sides, or whose results table has rows that
    /// overlap, leave a result between 1 and the die's sides out, or name a result outside it.
    /// An empty table is allowed: a roll whose result only a later instruction reads.
    DieTable,
    /// An [`Effect::RollAgain`] outside the instructions of an [`Effect::RollDie`]: there is no
    /// roll for it to repeat (see CR 706.3c).
    RollAgain,
    /// A face with the subtype Siege does not list [`Ability::siege`] exactly once, or a face
    /// without it lists it (see CR 310.12b).
    Siege,
    /// A card lists [`crate::CastingOption::Disturb`] on one face alone or with two different
    /// costs, or lists it and has no transforming back face (see CR 702.146a), or one of its
    /// faces replaces the move of every object of a name rather than its own.
    Disturb,
    /// A card lists [`crate::CastingOption::MoreThanMeetsTheEye`] on one face alone or with two
    /// different costs, or lists it and has no transforming back face (see CR 702.162a).
    MoreThanMeetsTheEye,
    /// A face with [`crate::CastingOption::Megamorph`] that is no creature card, or one with
    /// [`crate::CastingOption::Disguise`] or [`crate::CastingOption::DisguiseReduced`] that is an
    /// instant or sorcery card, which can't be turned face up. Any permanent card may have
    /// disguise, as a land and an Equipment do. Of casting a card face down ([CR 702.168c]): "A
    /// disguise ability allows you to do so."
    ///
    /// [CR 702.168c]: https://yawgatog.com/resources/magic-rules/#R702168c
    FaceDownCost,
    /// A [`crate::CastingOption::AdditionalForFlash`] with no cost, or on a face that may be cast
    /// at instant speed without it.
    FlashCost,
    /// An [`Ability::mana`] whose cost mills or exiles cards from a library ([`crate::CostPart::Mill`], [`crate::CostPart::ExileTop`]): an ability whose cost
    /// moves a card from a library is no mana ability
    /// ([CR 605.1a](https://yawgatog.com/resources/magic-rules/#R6051a)): "An activated ability
    /// is a mana ability if it meets all of the following criteria: ... its cost and effect
    /// don't move any card to or from a library."
    MillingManaAbility,
    /// The first target spec of an ability or of a mode is [`crate::TargetSpec::distinct`]:
    /// no earlier target for it to differ from.
    DistinctFirst,
    /// A spell's target spec is [`crate::TargetSpec::other`], which excludes the ability's
    /// source, and a spell has no source on the battlefield to exclude.
    OtherOnSpell,
    /// More than four target specs of one ability or mode are linked by
    /// [`crate::TargetSpec::distinct`]: from the first through the last distinct one.
    TooManyDistinct,
    /// A face lists more casting options than a cast has bits for ([`crate::Castings::MOST`]).
    TooManyCastingOptions,
    /// A face's second [`crate::Ability::spell`] that no [`CastingOption::ability`](crate::CastingOption::ability)
    /// names: a cast has only the first ([`Face::spell_ability`](crate::Face::spell_ability)),
    /// so the second never happens.
    UnreachedSpellAbility,
    /// A [`Modification::LoseKeywords`] or [`Modification::CantHaveKeywords`] of no keyword,
    /// or of an intrinsic mana ability of a basic land type ([`crate::Keywords::PLAINS_MANA`]),
    /// which is not a keyword ability a card can lose by name.
    LostKeywords,
    /// A [`crate::SpellCost::PerExtraTarget`] anywhere but a spell's own static ability that
    /// works on the stack, for its caster and every spell (strive's, [`crate::Ability::strive`]):
    /// its colored increase is added only to the spell's own total cost.
    Strive,
    /// A [`crate::SpellCost::Life`] of no life, outside a static ability, or for spells whose
    /// filter accepts one with no target ([`Filter::needs_a_target`](crate::Filter)): the life
    /// is checked as targets are chosen.
    TargetLife,
    /// A [`crate::SpellCost::LessMana`] with an {X}, hybrid or Phyrexian symbol, whose choice
    /// as the reduction applies (see CR 118.7e) no player is asked.
    /// Or a [`crate::SpellCost::LessColoredMana`] or [`crate::SpellCost::MoreColoredMana`] with a symbol of no color, or read from a target.
    ReductionSymbols,
    /// A [`crate::ManaChange::Adds`] with [`crate::Added::AnyColor`] of zero mana, or one that
    /// asks for a type of mana produced and adds any other, or an [`crate::Effect::ChangeMana`] that
    /// adds [`crate::Added::Counted`].
    ManaChange,
    /// More than one of [`crate::CastTerms::instead`], [`crate::CastTerms::free`] and
    /// [`crate::CastTerms::waterbends_mana_value`], or an `instead` of a cost that is not
    /// generic mana alone, the one kind a casting permission keeps.
    CastInstead,
    /// [`crate::Measure::ForGenericX`] ([`crate::CostPart::waterbend_x`]) in a cost whose mana
    /// has no {X} for it to pay.
    GenericX,
    /// An activation cost with {X} that is reduced on a condition
    /// ([`crate::Ability::costs_less_mana_if`]), or a reduction of {X}.
    ReducedX,
    /// A [`crate::CostPart::Choose`] that names anything but the objects of one zone
    /// ([`crate::Objects::All`]) or several such sets together ([`crate::Objects::And`]).
    Choose,
    /// [`crate::KeywordEffect::Haunt`] outside [`Ability::haunt`] or [`Ability::haunt_spell`],
    /// [`crate::TriggerEvent::PutIntoGraveyardByResolving`] outside [`Ability::haunt_spell`], or
    /// [`crate::TriggerEvent::HauntedCreatureDies`] on a face that has no haunt ability.
    Haunt,
}
