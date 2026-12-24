//! [`Malformed`]: what the definition check refuses, and how its build failure says it.

// Named only by the rustdoc links below.
#[cfg(doc)]
use crate::{
    ability::Ability,
    continuous::{MODIFY_PARTS, Modification},
    definition::Face,
    effect::{Amount, Condition, Effect, Objects, Players},
    filter::Filter,
};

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
    /// An [`Effect::AddCountersUpTo`], [`Effect::EntersWithAdditional`] or
    /// [`Effect::ReturnTransformed`] that gives no counters.
    NoCounters,
    /// An [`Effect::PreventDamage`] to the permanents of a filter that means something only a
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
    /// [`Objects::Each`] outside an [`Effect::ForEachObject`]: no object it can refer to.
    Each,
    /// [`Players::DefendingPlayer`] outside a triggered ability on its creature's attack
    /// ("Whenever this creature attacks", "Whenever equipped creature attacks"): the only
    /// abilities that record which player the creature attacks.
    DefendingPlayer,
    /// [`Condition::Paid`] of a kind of cost its face has no [`crate::CastingOption`] for
    /// (including [`crate::CastingKind::SecondKicker`] without two kicker options), a face
    /// with more than two [`crate::CastingOption::Kicker`] entries, or [`Amount::TimesKicked`]
    /// on a face without [`crate::CastingOption::Multikicker`], or madness's discard
    /// ([`crate::Ability::madness`]) on a face without [`crate::CastingOption::Madness`] or
    /// outside the hand.
    Paid,
    /// [`Modification::Grant`] of an ability past the end of its face's [`Face::grants`].
    Grant,
    /// [`Modification::LoseAbility`] of an ability past the end of its face's abilities, or
    /// said by anything but a static ability of the permanent about itself: the index names
    /// an ability of the face it is printed on.
    Lost,
    /// [`Modification::SetName`] outside a static ability with no condition that affects its
    /// own permanent or the one it is attached to, or [`Modification::ControlBy`] outside a
    /// resolving effect.
    NameOrControl,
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
    /// an activated ability with {X} in its mana cost or of "When this enters".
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
    /// [`Effect::AddMana`] or [`Effect::AddProduct`] outside a mana ability, whose activator
    /// chooses the kind
    /// ([CR 605.1a](https://yawgatog.com/resources/magic-rules/#R6051a)). Other effects use
    /// [`Effect::AddManaOfKind`] or ask on resolution with [`Effect::AddManaInAnyCombination`].
    AddMana,
    /// [`Effect::EndTurn`] in a replacement ability, where no spell or ability is resolving.
    EndTurn,
    /// [`Effect::RestartGame`] or [`Effect::Subgame`] outside a spell or nonmana ability.
    NewGame,
    /// [`Effect::CounterInto`] a zone other than exile or the top of its owner's library, which
    /// are the places the engine puts a countered spell instead of its owner's graveyard.
    Countered,
    /// [`Effect::Delay`] of an ability its face does not have, or of one that is not a
    /// delayed triggered ability ([`crate::Trigger::next`]): nothing would wait for it. Or
    /// one carrying a set named by what is in it ([`Objects::All`] and the like), where it
    /// carries one object. Or [`Effect::Reflexive`] of an ability that is not written with
    /// [`crate::Trigger::REFLEXIVE`], or an [`Effect::Delay`] of one that is. Or
    /// [`Effect::GrantTrigger`] of an ability whose trigger states no duration
    /// ([`crate::Trigger::until`]), or an [`Effect::Delay`] with a duration other than
    /// "this turn" on the carried object. Or an exert
    /// ability ([`crate::Ability::exert`]) linked to one not written with
    /// [`crate::Trigger::REFLEXIVE`].
    Delayed,
    /// [`Objects::Granter`] in an ability that is not activated, or beside what its cost took
    /// ([`Objects::Paid`]): the engine keeps one object as an ability is activated.
    Granter,
    /// Targets compared with each other in a way the rules do not read:
    /// [`crate::TargetSpec::sharing`] of anything but [`crate::Quality::CreatureType`] of a
    /// fixed number of permanents, or [`crate::TargetSpec::total_at_most`] of a fixed number
    /// of targets, of players or spells, or of an amount not known as the targets are chosen.
    TargetsTogether,
    /// A batched trigger must listen for a supported zone change with a plural subject, or for
    /// counters put.
    BatchedTrigger,
    /// "For the first time each turn" ([`crate::Ability::first_time_each_turn`]) on a trigger
    /// that is not about the ability's own object or a player's life gain or loss
    /// ([`crate::Trigger::takes_first_time`]).
    FirstTime,
    /// [`Condition::FirstCountersThisTurn`] anywhere but as the whole intervening "if" of a
    /// counters-put trigger ([`crate::TriggerEvent::CountersPut`]), or of anything but the
    /// permanent the counters were put on ([`Objects::TriggeredOn`]).
    FirstCounters,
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
    /// An expend trigger ([`crate::TriggerEvent::Expends`]) whose threshold is 0: expend N
    /// requires N of 1 or more.
    Expends,
    /// [`crate::TriggerEvent::AttacksWith`] names its creature by a filter only to say "attacks
    /// alone" (exalted's "a creature you control attacks alone"): no printed card counts other
    /// attackers beside a creature it names by filter.
    AttacksWithFilter,
    /// [`Amount::Carried`] or [`Objects::Carried`] in an ability that carries nothing: one that no
    /// effect made and whose trigger leaves it none.
    Carried,
    /// [`Amount::SpellsCastBefore`] outside a triggered ability of a spell being cast, the
    /// ability that keeps it as it triggers, or [`Amount::TimesReplicated`] outside a "when you
    /// cast this spell" one.
    CastBefore,
    /// An [`Amount::Tally`](crate::Amount::Tally) the kernel does not keep: a tally kept as
    /// yes or no ([`crate::Tally::is_flag`]) used as a number, or compared with anything but 0
    /// or 1, of a span it is not kept for ([`crate::Tally::kept_for`]), or
    /// of the permanents a filter accepts, where the filter reads more than a permanent as it enters.
    Tally,
    /// [`Objects::TriggeredOn`] in an ability that is not triggered: no event was about anything.
    TriggeredOn,
    /// [`Effect::Choose`] with a prompt that is not a pick of one object, which is the one
    /// choice the interpreter asks; or a hidden pick that is not optional, or not among the
    /// cards of a hand or library each player has ([`Objects::InZoneOf`]), the one kind of
    /// candidates whose filter determinization deals a hidden pick's card from.
    Chosen,
    /// [`Effect::ModifyByChoice`](crate::Effect::ModifyByChoice) with fewer than two choices,
    /// or one that does not give exactly one keyword.
    KeywordChoice,
    /// [`Effect::AddManaInAnyCombination`](crate::Effect::AddManaInAnyCombination) of fewer
    /// than two colors: one color is [`Effect::AddManaOfKind`](crate::Effect::AddManaOfKind).
    ManaCombination,
    /// [`Objects::InZoneOf`] a zone the players share: each has a library, a hand and a graveyard
    /// of their own, and no other ([CR 400.1](https://yawgatog.com/resources/magic-rules/#R4001)).
    ZoneOf,
    /// [`Effect::PermitCast`] for a duration other than this turn or for as long as the card
    /// stays where it is, which are the two a permission lasts.
    Permitted,
    /// A cast offer names multiple players. Use [`Effect::ForEachPlayer`] to give each
    /// player a separate offer in turn order.
    CastPlayer,
    /// A mana-value limit requires a cast without paying its mana cost.
    CastLimit,
    /// The terms of an [`Effect::MayCast`] say something only a lasting permission can
    /// ([`Effect::PermitCast`]), such as "on a later turn".
    OfferTerms,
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
    /// [`Effect::Fateseal`] of a number of cards other than one, which is all the engine fateseals.
    Fateseal,
    /// [`Effect::Dig`] of another player's library that does more than exile cards face down
    /// ([`crate::Taken::FaceDown`]), or one that exiles none of them, or does not put the rest
    /// on the bottom in a random order. Also one that exiles by card type and puts cards on
    /// top, one that takes a divided amount, and a [`crate::PutTo::BattlefieldOrHand`] that is
    /// not the one card of a [`crate::Taken::Choose`].
    Dig,
    /// [`crate::Duration::UntilAnotherExiledWithThis`] on an instruction other than
    /// [`Effect::PermitCast`].
    UntilAnotherExiled,
    /// A [`crate::Governed::SpellCap`] the engine cannot count. The engine counts every spell
    /// a player cast this turn, so it can cap all spells at any number, and it notes whether
    /// the player cast a noncreature spell, so it can cap noncreature spells at one.
    SpellCap,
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
    /// name, or restricts a card type by more than the types themselves.
    ChosenAmong,
    /// What an object was, asked after an instruction of the same effect moved it, where the
    /// interpreter keeps no such answer
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the effect uses
    /// the object's last known information." It keeps a moved target's controller, power,
    /// toughness, mana value and counters, and who controlled each of [`Objects::Those`].
    /// So this is [`Condition::Is`], [`Condition::EnteredThisTurn`] or [`Condition::Token`]
    /// of a target, the ability's source, what that is attached to or what it triggered on,
    /// once moved, and the controller, the owner or a number of any of those but a target.
    LastKnown,
    /// An effect on [`Objects::Everywhere`] cannot change a characteristic the kernel
    /// does not compute outside the battlefield. It can change types, colors or keywords,
    /// or grant escape or retrace in a graveyard.
    Everywhere,
    /// An off-battlefield self-static ability that changes something outside the supported
    /// card types, subtypes, colors, and base power and toughness.
    OffBattlefieldSelfStatic,
    /// [`Modification::Chosen`] in a resolving effect or with an unsupported kind/mode: the
    /// chosen value is one the permanent with a static ability remembers, and only color
    /// (add/set), creature type (add), and basic land type (add/set) are supported.
    ChosenColor,
    /// An [`Ability::room`] that leads to a room its face does not have, or on a face that is
    /// no dungeon.
    Room,
    /// A [`crate::Rewrite::EntersWithCounters`] of an amount other than a number, X, a
    /// count of the cards exiled with the permanent (those exiled to pay its spell's cost), or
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
    /// `Effect::FlipCoin`, `Effect::ExileLinked`, `Effect::ExileUntilThisLeaves`,
    /// `Effect::Mutate`, or `Effect::PutOntoBattlefield` with `attacking` or `linked`) in an
    /// ability that has no source: a dungeon room (CR 309.4c), an emblem's ability, or a
    /// designation's ability.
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
    /// An instruction that puts a decayed counter on a permanent, on a face whose
    /// [`Face::grants`] list no [`Ability::decayed`]: the counter gives the creature that
    /// triggered ability, which layer 6 grants from there.
    DecayedCounter,
    /// An instruction that puts an exalted counter on a permanent, on a face whose
    /// [`Face::grants`] list no [`Ability::exalted`]: the counter gives the permanent that
    /// triggered ability, which layer 6 grants from there.
    ExaltedCounter,
    /// A permanent that enters with more kinds of counter than
    /// [`crate::effect::MOST_ARRIVAL_COUNTERS`], or with one kind listed twice.
    ArrivalCounters,
    /// An [`Effect::PreventDamage`] whose `then` names no [`crate::Trigger::REFLEXIVE`] ability
    /// of the face, or that does more than prevent the next damage to you.
    PreventionRider,
    /// An [`Effect::ForEachColor`] of anything but an [`Effect::Choose`] with
    /// [`crate::Purpose::ChooseOfColor`] among permanents and the counters put on it.
    ForEachColor,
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
    /// ability's targets on the stack, or "change the target" of a target without
    /// [`crate::TargetSpec::single_target`].
    ChangeTargets,
    /// [`crate::Duration::WhileControlled`] or [`crate::Duration::WhileAttached`] on an
    /// instruction that affects no object whose controller or attachment it could follow: only
    /// [`Effect::Modify`] and [`Effect::ChangeText`] take them.
    WhileControlled,
    /// [`crate::Duration::WhileAffectedHas`] on an instruction other than [`Effect::Modify`],
    /// which affects no permanent whose counters it could follow.
    WhileAffectedHas,
    /// [`crate::Duration::WhileAttachedToIt`] on an instruction other than a change of control
    /// ([`Effect::Modify`]) or an [`Effect::BecomeCopy`], or kept by other objects than
    /// [`crate::Objects::This`] and [`crate::Objects::Carried`].
    WhileAttachedToIt,
    /// An [`Effect::PutOntoAttached`] that may name several cards, or has one attack.
    PutOntoAttached,
    /// [`crate::Duration::WhileSource`] on a spell's or a static ability's instruction, which
    /// has no permanent as its source to follow, or on an instruction other than
    /// [`Effect::Modify`], [`Effect::ChangeRule`] and [`Effect::PermitCast`]; or [`crate::Duration::EndOfCombat`] on
    /// [`Effect::PermitCast`].
    WhileSource,
    /// An [`Effect::AddManaKept`] whose mana would last until anything but the end of the
    /// turn or of combat.
    KeptMana,
    /// A face lists [`Ability::suspend`] without [`crate::SUSPEND_UPKEEP`] and
    /// [`crate::SUSPEND_CAST`] right after it, or one of those two without suspend before it.
    Suspend,
    /// An equip ability ([`Ability::equip_quality`]) whose target names more than one
    /// quality after "creature you control", or one other than a subtype or a supertype:
    /// none its "Equip [quality]" line can say (see CR 702.6c).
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
    /// A face with the subtype Siege does not list [`Ability::siege`] exactly once, or a face
    /// without it lists it (see CR 310.12b).
    Siege,
    /// A face with [`crate::CastingOption::Megamorph`] or [`crate::CastingOption::Disguise`]
    /// that is no creature card: the face-down routes turn up only a creature card.
    FaceDownCost,
    /// A [`crate::CastingOption::AdditionalForFlash`] with no cost, or on a face that may be cast
    /// at instant speed without it.
    FlashCost,
    /// An [`Ability::mana`] whose cost mills ([`crate::CostPart::Mill`]): an ability whose cost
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
    /// A [`Modification::LoseKeywords`] or [`Modification::CantHaveKeywords`] of no keyword,
    /// or of an intrinsic mana ability of a basic land type ([`crate::Keywords::PLAINS_MANA`]),
    /// which is not a keyword ability a card can lose by name.
    LostKeywords,
    /// A [`crate::SpellCost::PerExtraTarget`] anywhere but a spell's own static ability that
    /// works on the stack, for its caster and every spell (strive's, [`crate::Ability::strive`]):
    /// its colored increase is added only to the spell's own total cost.
    Strive,
    /// A [`crate::SpellCost::LessMana`] with an {X}, hybrid or Phyrexian symbol, whose choice
    /// as the reduction applies (see CR 118.7e) no player is asked.
    ReductionSymbols,
    /// A [`crate::ManaChange::Adds`] with [`crate::Added::AnyColor`] of zero mana, or one that
    /// asks for a type of mana produced and adds any other.
    ManaChange,
    /// More than one of [`crate::CastTerms::instead`], [`crate::CastTerms::free`] and
    /// [`crate::CastTerms::waterbends_mana_value`], or an `instead` of a cost that is not
    /// generic mana alone, the one kind a casting permission keeps.
    CastInstead,
    /// [`crate::Measure::ForGenericX`] ([`crate::CostPart::waterbend_x`]) in a cost whose mana
    /// has no {X} for it to pay.
    GenericX,
    /// A [`crate::CostPart::Choose`] that names anything but the objects of one zone
    /// ([`crate::Objects::All`]) or several such sets together ([`crate::Objects::And`]).
    Choose,
}

impl Malformed {
    /// What is wrong and what to change in the card file, as the build failure says it. A
    /// card writer reads it with the card file open, so it names the builder, the entry or
    /// the field to change.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a message per variant.
    pub const fn says(self) -> &'static str {
        match self {
            Malformed::Flanking => {
                "a face with flanking has both halves: add `Keywords::FLANKING` to `.keywords(...)` and `Ability::flanking()` to `.abilities(...)`, or neither"
            }
            Malformed::FlankingGrant => {
                "a grant of flanking has both halves: list `Modification::AddKeywords(Keywords::FLANKING)` beside a `Modification::grant(n)` of an `Ability::flanking()` in the face's `.grants(...)`, or neither"
            }
            Malformed::DecayedCounter => {
                "a decayed counter gives its creature the whole keyword: list `Ability::decayed(n)` in the face's `.grants(...)`, where `n` is the index of an `Ability::decayed_sacrifice()` in its `.abilities(...)`"
            }
            Malformed::ExaltedCounter => {
                "an exalted counter gives its permanent the ability: list `Ability::exalted()` in the face's `.grants(...)`"
            }
            Malformed::ArrivalCounters => {
                "`counters` of a `PutOnto` or an `Arrival` lists each kind once, and at most `MOST_ARRIVAL_COUNTERS` kinds"
            }
            Malformed::PreventionRider => {
                "the `then` of an `Effect::PreventDamage` names by index an ability of the face written with `Trigger::REFLEXIVE`, and the shield prevents the next damage to you: build it with `prevent_next_damage_then`"
            }
            Malformed::ForEachColor => {
                "`for_each_color` takes `&sequence(&[choose(.., permanents, Prompt::new(Purpose::ChooseOfColor).most(1)), add_counters(those(), kind, n)])`"
            }
            Malformed::SearchRestriction => {
                "use a library search for a constrained search, with two alternatives and count two for one of each"
            }
            Malformed::ZeroDivisor => "`Amount::DividedBy` requires a positive divisor in `by`",
            Malformed::NoCounters => {
                "the number of counters is one or more: name it, or leave the instruction out"
            }
            Malformed::ShieldFilter => {
                "damage is prevented to whatever the filter accepts later: name the permanents without X, a target or another part of the resolving ability"
            }
            Malformed::ExpectedOneFace => {
                "this card's shape takes exactly one `Face`: remove the extra faces from `card(...)`, or pass the card's printed shape to `card_with_shape`"
            }
            Malformed::ExpectedTwoFaces => {
                "this card's shape takes two faces: list the back face after the front face in `card_with_shape`"
            }
            Malformed::ExpectedFusedFace => {
                "a split card with fuse takes three faces: its two halves, then `Face::fused(...)` for the combined spell"
            }
            Malformed::ExpectedDoors => {
                "a Room has four faces: write `room(&doors(name, &halves(left, right)))`, which adds those with both doors unlocked and with neither"
            }
            Malformed::Doors => {
                "`Trigger::UNLOCKS_THIS_DOOR` is an ability of a half of a Room, about itself (`Subject::This`)"
            }
            Malformed::FaceUse => {
                "the faces are out of order: list the card's generated printed faces front first, then any `Face::prototyped()`, `Face::bestowed()` or `Face::fused(...)` face"
            }
            Malformed::Target => {
                "an `Objects::Target(n)` or `Players::Target(n)` has no matching target: give the ability a `TargetSpec` at index n in `.targeting(...)`, of a player kind for `Players::Target` and an object kind for `Objects::Target`, with `count` at least the number required; an ability target's filter is `Filter::Any`, and divided damage needs a `TargetSpec` ranging from zero or one to the fixed damage total"
            }
            Malformed::ThatPlayer => {
                "`Players::ThatPlayer` names no player here: use it only inside `for_each_player(...)`, in the effect of a replacement of draws or in a trigger whose event names a player (a cast, discard, damage to a player, step, draw or player-attack trigger), and otherwise name the player (`you()`, `Players::Target(n)`, `Players::ControllerOf(...)`)"
            }
            Malformed::Each => {
                "`Objects::Each` names no object here: use it only inside `for_each_object(...)`, and otherwise name the objects (`those()`, `Objects::Target(n)`)"
            }
            Malformed::DefendingPlayer => {
                "`Players::DefendingPlayer` names no player here: use it only in a triggered ability on this creature's or the equipped or enchanted creature's attack (`Trigger::ATTACKS`), which records the player that creature attacks"
            }
            Malformed::Paid => {
                "`Condition::Paid` (or `Amount::TimesKicked`) asks about a cost the face cannot be cast with, or the face lists more than two `CastingOption::Kicker` entries: add the matching `CastingOption` to the face's `.casting(...)` (two kickers for `CastingKind::SecondKicker`, `CastingOption::Multikicker` for `Amount::TimesKicked`), or remove the condition"
            }
            Malformed::Grant => {
                "`Modification::Grant(ix)` points past the face's `.grants(...)`: add the granted ability to `.grants(...)`, or fix the index"
            }
            Malformed::GrantOthers => {
                "`Modification::GrantOthers` belongs in an `Effect::Modify` of the last of the face's `.abilities(...)`, followed by `.grants_its_others()`, and the abilities and keywords it grants must fit in `MODIFY_PARTS` with the effect's other parts"
            }
            Malformed::MultiplyPt => {
                "`Modification::MultiplyPt` belongs in an `Effect::Modify`, with a `factor` of 2 or 3 and at least one of `power` and `toughness`"
            }
            Malformed::Different => {
                "`TargetSpec::different` takes a quality with one value for each object: `Quality::Name` or `Quality::Power` on a spec that chooses several objects and requires none, or `Quality::Controller` on permanents, either so or as a fixed number of two or more"
            }
            Malformed::ExactlyX => {
                "`TargetSpec::exactly_x` belongs on the own target of a spell, of an activated ability with {X} in its mana cost or of \"When this enters\", not on a mode's or on another triggered ability's, whose X nothing limits to the legal targets"
            }
            Malformed::XFromCost => {
                "`Ability::x_from_cost` belongs on an activated ability with no mana in its cost and one chosen part, which sacrifices one permanent that a filter such as `mana_value_is_x()` compares with X, and a cost with such a part needs it"
            }
            Malformed::PaidTarget => {
                "`TargetSpec::if_paid` and `unless_paid` belong on a spell's own target, one of them at most: put `.only_if(&Condition::Paid(..))` on a triggered ability that asks what was paid"
            }
            Malformed::Lost => {
                "`Modification::LoseAbility(ix)` belongs in a static ability whose `LayerSpec` affects `Objects::This`, and its index must name one of the face's own `.abilities(...)`"
            }
            Malformed::NameOrControl => {
                "`Modification::SetName` belongs in a static ability with no condition whose `LayerSpec` affects `Objects::This` or `Objects::AttachedTo`, and `Modification::ControlBy` in an `Effect::Modify`"
            }
            Malformed::Under => {
                "the controller named by `PutOnto::under` or `return_transformed_under(...)` may be several players: name one player, or wrap the instruction in `for_each_player(...)` and put it under `Players::ThatPlayer`"
            }
            Malformed::NoModification => {
                "a `LayerSpec` or an `Effect::Modify` lists no `Modification`: add what it changes, or remove it"
            }
            Malformed::Parts => {
                "an `Effect::Modify` lists more modifications than `MODIFY_PARTS`: split it into two `Effect::Modify` instructions in a `sequence(...)`"
            }
            Malformed::Copy => {
                "a copy names a `CopyException` past the face's `.excepts(...)`, or a `CopyChange::Has(ix)` names an ability past its `.grants(...)`: add the exception or the ability to the face, or fix the index"
            }
            Malformed::AddMana => {
                "`Effect::AddMana` and `Effect::AddProduct` let the activator choose the kind, which only a mana ability (`Ability::mana`, `Ability::mana_of`) can do: use `Effect::AddManaOfKind` for a fixed kind or `Effect::AddManaOfOneColor` or `Effect::AddManaInAnyCombination` to ask on resolution"
            }
            Malformed::NewGame => {
                "`Effect::RestartGame` and `Effect::Subgame` belong in a spell or an activated or triggered ability: move them out of the replacement or mana ability"
            }
            Malformed::EndTurn => {
                "`Effect::EndTurn` cannot be in a replacement ability: move it to a spell, or an activated or triggered ability"
            }
            Malformed::Countered => {
                "`Effect::CounterInto` takes only `Zone::Exile` or `Zone::Library`: escalate any other zone in `data/card-escalations.json`"
            }
            Malformed::Cost => {
                "an `Effect::Unless` or cumulative upkeep cost must be mana alone, life alone, (for `Effect::Unless`) `CostPart::GenericFor(amount)` alone, the discard of one card from hand, the sacrifice of one permanent, or (for `Effect::Unless`) the tapping of one permanent or `CostPart::waterbend(n)` beside n generic mana: escalate any other cost in `data/card-escalations.json`"
            }
            Malformed::UnlessX => {
                "an `Effect::Unless` cost with {X} needs {X} in the mana cost of its spell or the activation cost of its ability, which announces the value"
            }
            Malformed::Fateseal => {
                "`Effect::Fateseal` takes only `Amount::Fixed(1)`: escalate any other count in `data/card-escalations.json`"
            }
            Malformed::Dig => {
                "`Effect::Dig` of a library apart from the looker's works only with `Taken::FaceDown` of one or more cards and `LibraryRest::Bottom(LibraryOrder::Random)`; `Taken::ExiledOneOfEachType` puts nothing on top, `Taken::IntoHand` takes no divided amount, and `PutTo::BattlefieldOrHand` works only in a `Taken::Choose` with a count of 1, and `PutTo::BattlefieldFaceDown` only in a look"
            }
            Malformed::UntilAnotherExiled => {
                "`Duration::UntilAnotherExiledWithThis` (\"until you exile another card with this creature\") works only with `Effect::PermitCast`"
            }
            Malformed::SpellCap => {
                "`Governed::SpellCap` caps either `Filter::Any` at any limit or noncreature spells (`Filter::Not(&Filter::Types(Types::CREATURE))`) at one: escalate any other cap in `data/card-escalations.json`"
            }
            Malformed::BlockedBy => {
                "`BlockedBy::AtLeast` needs two or more blockers and `BlockedBy::AtMost` one or more: for \"can't be blocked\", use `Governed::BeBlocked`"
            }
            Malformed::Rules => {
                "a prohibition on casting or entering from a zone needs valid source zones and `When::Never`"
            }
            Malformed::ModeRange => {
                "`Modal.choose` is `ModeCount::exactly(n)` with 1 <= n <= 5 and no more than the modes (unless `repeat`), or `ModeCount::range(1, n)` of a spell of n <= 5 modes (\"Choose one or both\" or \"Choose one or more\"), or `ModeCount::up_to` of the ability's n <= 5 modes, or `ModeCount::pawprints(n)` with n <= 5, `repeating()` and every mode `Mode::pawprints(1..=n)`: escalate any other count in `data/card-escalations.json`"
            }
            Malformed::ChosenAmong => {
                "`Effect::ChooseValue.among` restricts a card name, or a card type by `Filter::Types` or `Filter::Not` of one: drop it or escalate the card in `data/card-escalations.json`"
            }
            Malformed::LastKnown => {
                "a condition or amount reads an object that an earlier instruction of the same effect moved: read it before the move, or read it of a target or `Objects::Those`, whose controller and numbers are kept"
            }
            Malformed::Delayed => {
                "`Effect::Delay` or `Effect::ExtraTurn` must name, by index, one of the face's own abilities whose trigger is delayed (`Trigger::next()`; for an extra turn, a step trigger of that turn), and a delay carries one object, not a set such as `Objects::All`. `Effect::Reflexive` must name one whose trigger is `Trigger::REFLEXIVE`, which `Effect::Delay` may name only for a carried object this turn. `Effect::GrantTrigger` must name one whose trigger states a duration (`Trigger::until`), which no `Effect::Delay` may name"
            }
            Malformed::Carried => {
                "`Objects::Carried` and `Amount::Carried` work only in a delayed triggered ability (`Trigger::next()`), `Objects::Carried` also in a \"becomes attached\" or \"one or more ... enter\" trigger, and `Amount::Carried` also in a damage, life-gain, \"whenever you attack\" or \"one or more\" counters-put trigger: name the object or the amount directly here"
            }
            Malformed::PlayersWho => {
                "`Recipients::PlayersWho` works only in `Effect::DealDamage`: name the players directly here"
            }
            Malformed::Tally => {
                "this tally is kept as yes or no, so it can only be compared with 0 or 1 this turn (`Condition::Compare` with `AtLeast 1`, `MoreThan 0`, `Equal 0` or `LessThan 1`); only `Tally::SpellsCast` is kept for `Span::ThisGame`, and the filter of `Tally::EnteredMatching` reads only the permanent that entered and the players"
            }
            Malformed::CastBefore => {
                "`Amount::SpellsCastBefore` works only in a cast trigger (`TriggerEvent::Casts`), and `Amount::TimesReplicated` only in a \"when you cast this spell\" one (with `Subject::This`): move the instruction there"
            }
            Malformed::AttacksWithFilter => {
                "only \"attacks alone\" names a creature by filter; say \"this creature\" or \"equipped creature\""
            }
            Malformed::Granter => {
                "`Objects::Granter` works only in an activated ability the face grants (`.grants(...)`) whose effect does not also name `Objects::Paid`"
            }
            Malformed::TargetsTogether => {
                "`TargetSpec::sharing` takes `Quality::CreatureType` of a fixed number of permanents, and `TargetSpec::total_at_most` an optional number of permanents or graveyard cards and `Amount::Fixed`, `Amount::X` or `Amount::Carried`"
            }
            Malformed::BatchedTrigger => {
                "a batched trigger needs a filtered subject and a supported zone-change event"
            }
            Malformed::Acts => {
                "an act trigger's set holds acts of one kind (a player's, a permanent's, or day and night changing) and never `Act::Expend`, and day and night changing is for `Players::EachPlayer`"
            }
            Malformed::Expends => "an expend trigger's amount must be 1 or more",
            Malformed::FirstTime => {
                "\"for the first time each turn\" works only on a trigger about this object (`Subject::This`) or on `TriggerEvent::GainsLife` or `TriggerEvent::LosesLife`, and never on a delayed or batched one"
            }
            Malformed::PutCounter => {
                "`Condition::PutCounterThisTurn` asks only of lore counters put on `Objects::This`"
            }
            Malformed::FirstCounters => {
                "`Condition::FirstCountersThisTurn` is only the whole `only_if` of a `Trigger::counters_put` ability, or its negation, and asks of `Objects::TriggeredOn`"
            }
            Malformed::DoOnceWithoutChoice => {
                "\"do this only once each turn\" needs an effect that offers a choice: put the action in `may(...)`, `Effect::MayPay`, `Effect::MayPayAnyCounters` or `Effect::MayCast`"
            }
            Malformed::TriggeredOn => {
                "`Objects::TriggeredOn` and `Amount::TimesResolvedThisTurn` need a triggered ability, and `ExileMatch::SharesTypeWithTriggeringSpell` a cast trigger: move the instruction into one"
            }
            Malformed::Chosen => {
                "`Effect::Choose` must pick exactly one object (a pick prompt with `most` 1), and a hidden pick, which may take up to `most` cards, must be optional and among the cards of a hand or library (`Objects::InZoneOf`)"
            }
            Malformed::KeywordChoice => {
                "`Effect::ModifyByChoice` needs two or more choices, each a `Modification::AddKeywords` of exactly one keyword"
            }
            Malformed::ManaCombination => {
                "`Effect::AddManaInAnyCombination` needs two or more colors: use `Effect::AddManaOfKind` for one"
            }
            Malformed::ZoneOf => {
                "`Objects::InZoneOf` takes only `Zone::Battlefield`, `Zone::Library`, `Zone::Hand` or `Zone::Graveyard`: for exile or the stack, use `Objects::All`"
            }
            Malformed::Permitted => {
                "`Effect::PermitCast` takes `Duration::EndOfTurn`, or `Duration::Indefinite` for as long as the card stays exiled: change the duration, or escalate the card in `data/card-escalations.json`"
            }
            Malformed::CastPlayer => {
                "`Effect::MayCast` names one player: wrap it in `for_each_player(...)` with `Players::ThatPlayer` to give each player an offer in turn order"
            }
            Malformed::CastLimit => {
                "an `Effect::MayCast` with `free_below` must also be `CastTerms::free`"
            }
            Malformed::OfferTerms => {
                "the `terms` of an `Effect::MayCast` may set only `free`, `any_mana` and `exiled_instead`: use `Effect::PermitCast` for the rest"
            }
            Malformed::ExilePlayer => {
                "`Effect::ExileUntil` and `Effect::RevealUntil` read one library: name one player, or wrap it in `for_each_player(...)` with `Players::ThatPlayer`"
            }
            Malformed::ChosenColor => {
                "`Modification::Chosen` works only in a static ability for Color (add/set), CreatureType (add), or BasicLandType (add/set)"
            }
            Malformed::Room => {
                "an `Ability::room` belongs on a face of type Dungeon, and each name in its `leads_to` must be the name of another `Ability::room` of the same face, as the card prints it"
            }
            Malformed::EntersWith => {
                "`Replacement::enters_with_counters` takes `&Amount::Fixed(n)`, `&Amount::X`, `&Amount::TimesKicked` on a face with multikicker, or `&Amount::Count` of `Objects::ExiledWithThis` (or of `Objects::Matching` over it): escalate any other amount in `data/card-escalations.json`"
            }
            Malformed::OffBattlefieldSelfStatic => {
                "an off-battlefield self-static ability can add card types, subtypes, or colors, or set base power and toughness"
            }
            Malformed::Everywhere => {
                "`Objects::Everywhere` works only as what a static ability's `LayerSpec` affects, with no condition and with modifications that change types, subtypes, colors or keywords, or grant escape or retrace: elsewhere, use `Objects::All` with a zone"
            }
            Malformed::StatValue(_) => {
                "`Filter::Stat` compares with `StatValue::Amount` only where a caller evaluates it (not on a target), \"equal to\" only as the subject filter of a cast trigger (`Trigger::casts`) or the filter of a search (`Effect::Search`, `Effect::SearchZones`), and \"greater than\" only in a rule that prohibits casting spells: elsewhere, use `StatValue::Number` or `StatValue::X`, or escalate the card in `data/card-escalations.json`"
            }
            Malformed::SpellTargets => {
                "a 'spell that targets' filter is read only for a spell being cast or on the stack: `Filter::Targets` works only as the subject filter of a cast trigger (`Trigger::casts`), the filter of a spell target, or the spells of `Governed::SpellCosts`, and its `what` is `Recipients::Permanents` of `Objects::This` or of `Objects::All` on the battlefield, or `Recipients::Players` of `Players::You` or `Players::EachOpponent`"
            }
            Malformed::TwoStatValues => {
                "a filter compares stats with at most one value other than `StatValue::Number`, since its reader passes one evaluated number: escalate the card in `data/card-escalations.json`"
            }
            Malformed::ChosenValues => {
                "a filter reads at most one chosen value, with no other value than `StatValue::Number`, since its reader passes one number for X, and `Filter::Chosen` names no player or word: write \"the chosen player's\" as `Filter::Whose(&Players::Chosen)`, or escalate the card in `data/card-escalations.json`"
            }
            Malformed::CastCondition => {
                "a cast condition cannot read this permanent, its payments or a resolving spell"
            }
            Malformed::NeedsSource => {
                "a dungeon room, an emblem's ability or a designation's ability has no source object, so it cannot use `Effect::DealDamage`, `Effect::FlipCoin`, `Effect::ExileLinked`, `Effect::ExileUntilThisLeaves`, `Effect::Mutate`, or `Effect::PutOntoBattlefield` with `attacking` or `linked`: use an instruction that needs no source, or escalate the card in `data/card-escalations.json`"
            }
            Malformed::WardCost => {
                "`Ability::ward` takes `Cost::mana` of fixed mana, `CostPart::Life(n)` alone or with fixed mana, `CostPart::LifeFor(amount)` alone, one `CostPart::discard` or `CostPart::discard_at_random`, one `CostPart::sacrifice` or `CostPart::sacrifice_n`, or `CostPart::waterbend(n)` beside n generic mana, and `Effect::OnStack(StackEffect::Ward)` belongs only in `Ability::ward`: escalate any other ward cost in `data/card-escalations.json`"
            }
            Malformed::MayPayCost => {
                "`may_pay_cost` takes mana alone, `CostPart::Life(n)` alone or with mana, `CostPart::exile(n, Zone::Graveyard, ..)` alone or with mana, one `CostPart::PayCounters(kind, n)` with no mana, one `CostPart::collect_evidence(n)` with no mana, or one part that taps, or sacrifices, a number of permanents with no mana, with n above 0: escalate any other optional payment in `data/card-escalations.json`"
            }
            Malformed::ChangeTargets => {
                "`StackEffect::ChangeTargets` changes the targets of its ability's target spell or ability (`Objects::Target` of a spec that can choose a spell or an ability on the stack), and `TargetChange::ChangeTheTarget` needs that spec to be `with_a_single_target()`"
            }
            Malformed::WhileControlled => {
                "`Duration::WhileControlled` (\"until you lose control of the spell or the permanent it becomes\") and `Duration::WhileAttached` (\"until it becomes unattached\") work only with `Effect::Modify` and `Effect::ChangeText`"
            }
            Malformed::WhileAffectedHas => {
                "`Duration::WhileAffectedHas` (\"for as long as [it] has a [kind] counter on it\") works only with `Effect::Modify`"
            }
            Malformed::WhileAttachedToIt => {
                "`Duration::WhileAttachedToIt` (\"for as long as that Aura is attached to it\") works only with `Effect::BecomeCopy` and an `Effect::Modify` that only changes control, and names `Objects::This` or `Objects::Carried`"
            }
            Malformed::PutOntoAttached => {
                "`Effect::PutOntoAttached` puts one card onto the battlefield, never attacking: name one target, or wrap it in `for_each_object(...)` with `Objects::Each`"
            }
            Malformed::WhileSource => {
                "`Duration::WhileSource` (\"for as long as [this permanent] ...\") works only with `Effect::Modify`, `Effect::ChangeRule` and `Effect::PermitCast` in a triggered or activated ability of a permanent, and `Effect::PermitCast` doesn't take `Duration::EndOfCombat`"
            }
            Malformed::KeptMana => {
                "`Effect::AddManaKept` takes `Duration::EndOfTurn` or `Duration::EndOfCombat`"
            }
            Malformed::Suspend => {
                "`Ability::suspend(n, cost)` is followed by `SUSPEND_UPKEEP` and `SUSPEND_CAST`, in that order, and neither appears without it"
            }
            Malformed::EquipQuality => {
                "`Ability::equip_quality` targets `creature_you_control()`'s two parts followed by one quality, a `Filter::Subtype` (\"Equip Human\") or a `Filter::Supertypes` (\"Equip legendary creature\"): escalate any other equip quality in `data/card-escalations.json`"
            }
            Malformed::Craft => {
                "craft is `Ability::craft(Cost::of(mana, &CostPart::craft(Chosen::materials(filter, measure))))` as written, and `CostPart::Materials` belongs only in it"
            }
            Malformed::EachExiledColor => {
                "\"for each color among the exiled cards, add one mana of that color\" is `Ability::mana_of(cost, &Term::EACH_EXILED_COLOR)` as written"
            }
            Malformed::DieTable => {
                "`Effect::RollDie` rolls a die of at least one side, and its rows (`row(low, high, ...)`), in order, cover 1 to the die's sides once each, with \"N+\" written last as `row_up(N, ...)`: fix the row bounds"
            }
            Malformed::SizedToken => {
                "`Effect::CreateSizedTokens` creates a token of one face that has `Ability::sized_by_x()` and `*`/`*` power and toughness"
            }
            Malformed::Siege => {
                "every face with the subtype Siege lists `Ability::siege()` once, its intrinsic ability, and no other face lists it"
            }
            Malformed::FaceDownCost => {
                "`CastingOption::Megamorph` and `CastingOption::Disguise` belong on a creature card's face: a card cast face down with them turns face up as a creature"
            }
            Malformed::FlashCost => {
                "`CastingOption::AdditionalForFlash` lists the cost that buys flash, on a face that is no instant and has no flash: an optional cost of another spell is `CastingOption::Additional`"
            }
            Malformed::MillingManaAbility => {
                "an ability whose cost mills is no mana ability (CR 605.1a): write it `Ability::activated(cost)` with `.effect(&add_mana_of_kind(...))`, which uses the stack"
            }
            Malformed::DistinctFirst => {
                "`TargetSpec::distinct()` (\"another target\") excludes what earlier specs of its ability or mode chose, so it never goes on the first spec: drop it there"
            }
            Malformed::OtherOnSpell => {
                "a spell has no source on the battlefield for `TargetSpec::other()` to exclude: for \"another target\" after an earlier target of the spell, use `TargetSpec::distinct()`"
            }
            Malformed::TooManyCastingOptions => {
                "a cast names each casting option of its face by a bit, and has `Castings::MOST` of them: escalate a card that lists more in `data/card-escalations.json`"
            }
            Malformed::TooManyDistinct => {
                "at most four target specs of one ability or mode are linked by `TargetSpec::distinct()` (from the first through the last distinct one): escalate the card in `data/card-escalations.json`"
            }
            Malformed::LostKeywords => {
                "`Modification::LoseKeywords` and `Modification::CantHaveKeywords` name one or more keyword abilities and no intrinsic mana ability (`Keywords::INTRINSIC_MANA`): for \"loses all abilities\", use `Modification::LoseAllAbilities`"
            }
            Malformed::Strive => {
                "`SpellCost::PerExtraTarget` belongs only in a spell's own cost increase, `Ability::rule_change(&RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::PerExtraTarget(&cost))).on_the_stack().strive()`: escalate any other per-target cost change in `data/card-escalations.json`"
            }
            Malformed::ReductionSymbols => {
                "`SpellCost::LessMana` takes generic, colored and colorless symbols alone: escalate a reduction with an {X}, hybrid or Phyrexian symbol in `data/card-escalations.json`"
            }
            Malformed::CastInstead => {
                "`CastTerms::instead` is the whole cost of the cast, of generic mana alone: drop `free` or `waterbends_mana_value`, or the colored, hybrid or {X} part of the cost"
            }
            Malformed::Choose => {
                "`CostPart::choose(&objects)` chooses among `Objects::All { zone, filter }`, or several of those joined by `Objects::And`"
            }
            Malformed::Anchors => {
                "a card with anchor words lists them with `.anchors(&[\"Sultai\", \"Abzan\"])`, chooses once with `Replacement::choose_as_enters(ChosenKind::Anchor)`, and marks each ability with `.anchored(n)`, its word's place in the list"
            }
            Malformed::GenericX => {
                "`CostPart::waterbend_x()` pays for the {X} of the mana cost beside it: give that cost an {X}, or use `CostPart::waterbend(n)`"
            }
            Malformed::ManaChange => {
                "`Added::AnyColor(0)` adds no mana: pass at least 1 to `Added::AnyColor`; and a `ManaChange::Adds` that asks for a type of mana produced adds `Added::Of` that type"
            }
            Malformed::NotYet(_) => {
                "this vocabulary entry is declared, but no game carries it out until its mechanism is built (the entry is named in the error): build the mechanism and remove its refusal from `check`, or escalate the card in `data/card-escalations.json`"
            }
        }
    }
}
