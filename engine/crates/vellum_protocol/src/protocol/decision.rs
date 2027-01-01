//! The decision types: what the viewer is asked and what they may answer.

use serde::{Deserialize, Serialize};
use vellum_card::{CastingOption, CostKeyword, CostPart, ReducingKeyword, RewritingKeyword};
use vellum_messages::Msg;

use super::{DecisionId, DoorSide, Kind, Mana, ObjectId, Side, StackItem, Step, TargetRef};
use crate::prompt::PromptView;

/// A casting option ([`CastingOption`]) by its keyword.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CastingName {
    Kicker,
    StickerKicker,
    Offspring,
    Replicate,
    Impending,
    Awaken,
    Overload,
    Evoke,
    Dash,
    Warp,
    Alternative,
    /// A printed or granted escape cost.
    Escape,
    Mutate,
    Morph,
    /// A megamorph cost is a morph cost (CR 702.37b), with a name of its own.
    Megamorph,
    /// Cast face down with ward {2}.
    Disguise,
    Fuse,
    Prototype,
    Flashback,
    Miracle,
    /// Without paying the mana cost, the alternative cost a rule change gives, as
    /// Omniscience's "You may cast spells from your hand without paying their mana costs."
    WithoutPaying,
    Madness,
    Foretell,
    Blitz,
    Emerge,
    Bestow,
    Disturb,
    MoreThanMeetsTheEye,
    Retrace,
    Bargain,
    Casualty,
    Buyback,
    Entwine,
    Multikicker,
    Aftermath,
    Gift,
    Spectacle,
    Surge,
    WebSlinging,
    Sneak,
    JumpStart,
    Mayhem,
    Freerunning,
    Prowl,
    BeamMeUp,
    Cleave,
    Squad,
    Harmonize,
    Offering,
    Conspire,
    /// Collecting evidence as an optional additional cost. Its [`CastingCost::mana`] is what the
    /// whole spell then costs, where that differs from its mana cost, as Bite Down on Crime's
    /// does.
    Evidence,
    Teamwork,
    Additional,
    /// An optional additional cost that beholds something, as Osseous Exhale's "you may behold
    /// a Dragon".
    Behold,
    /// Reveal one card from hand without a battlefield alternative.
    Reveal,
    /// From the graveyard by an ability of the card that no keyword names, with the additional
    /// cost it asks for, as Alien Symbiosis is cast "by discarding a card".
    FromGraveyard,
    FromExile,
    /// Paying life equal to the spell's mana value rather than its mana cost, as a permission
    /// to cast it from the top of a library says (Gwenom, Remorseless).
    ForLife,
    /// Paying the player's counters rather than the mana cost: as many as the spell's mana value, as
    /// an offer to cast it says (Amped Raptor), or those a rule change names (Primal Prayers).
    /// [`CastingCost::mana`] holds them as the card writes them, "{E}{E}".
    ForCounters,
}

impl CastingName {
    /// Whether it casts the card face down, for {3} rather than its mana cost: morph, megamorph
    /// and disguise.
    #[must_use]
    pub const fn is_face_down(self) -> bool {
        matches!(self, Self::Morph | Self::Megamorph | Self::Disguise)
    }

    /// Whether the copy of a card cast this way prints the cost of the keyword in place of its
    /// mana cost, in the choice of how to cast it: blitz (`pKgGyMU878o 26:36.6`), dash
    /// (`mO8wiR8IHXU 24:56.8`), impending (`6aai5sMxV1o 4:23.9`), evoke, whose cost without mana
    /// is {0} (`rjPyWNcNT_Y 17:27.3`), emerge (`TbrYIs2juCw 54:35`), bestow (`sybcO8S7x6A 14:21.0`) and warp
    /// (`EyXrltZ1IBE 4:56.0`).
    #[must_use]
    pub const fn replaces_printed_cost(self) -> bool {
        matches!(
            self,
            Self::Blitz
                | Self::Dash
                | Self::Awaken
                | Self::Impending
                | Self::Evoke
                | Self::Emerge
                | Self::Bestow
                | Self::Warp
                | Self::MoreThanMeetsTheEye
        )
    }
}

impl From<CastingOption> for CastingName {
    fn from(option: CastingOption) -> CastingName {
        match option {
            CastingOption::Kicker { .. } => CastingName::Kicker,
            CastingOption::StickerKicker(_) => CastingName::StickerKicker,
            CastingOption::Offspring(_) => CastingName::Offspring,
            CastingOption::Replicate { .. } => CastingName::Replicate,
            // Chosen during the cast, so no offer of a cast lists it.
            CastingOption::Impending { .. } => CastingName::Impending,
            CastingOption::Awaken { .. } => CastingName::Awaken,
            CastingOption::Rewritten { keyword, .. } => match keyword {
                RewritingKeyword::Overload => CastingName::Overload,
                RewritingKeyword::Cleave => CastingName::Cleave,
            },
            CastingOption::Evoke { .. } => CastingName::Evoke,
            CastingOption::Dash(_) => CastingName::Dash,
            CastingOption::Warp { .. } => CastingName::Warp,
            CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. } => CastingName::Alternative,
            CastingOption::Escape { .. } => CastingName::Escape,
            CastingOption::Mutate { .. } => CastingName::Mutate,
            CastingOption::Morph(_) => CastingName::Morph,
            CastingOption::Megamorph(_) => CastingName::Megamorph,
            CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. } => {
                CastingName::Disguise
            }
            CastingOption::Fuse => CastingName::Fuse,
            CastingOption::Prototype { .. } => CastingName::Prototype,
            CastingOption::Miracle(_) => CastingName::Miracle,
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. } => {
                CastingName::Flashback
            }
            CastingOption::Madness(_) | CastingOption::MadnessPaying { .. } => CastingName::Madness,
            CastingOption::Foretell(_) => CastingName::Foretell,
            CastingOption::Blitz { .. } => CastingName::Blitz,
            CastingOption::Reduced { keyword, .. } => match keyword {
                ReducingKeyword::Emerge => CastingName::Emerge,
                ReducingKeyword::Harmonize => CastingName::Harmonize,
                ReducingKeyword::Offering => CastingName::Offering,
            },
            CastingOption::Bestow { .. } => CastingName::Bestow,
            CastingOption::Disturb(_) => CastingName::Disturb,
            CastingOption::MoreThanMeetsTheEye(_) => CastingName::MoreThanMeetsTheEye,
            CastingOption::FromExile => CastingName::FromExile,
            CastingOption::Retrace => CastingName::Retrace,
            CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardExiled { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. } => CastingName::FromGraveyard,
            CastingOption::Bargain => CastingName::Bargain,
            CastingOption::Casualty(_) | CastingOption::CasualtyX { .. } => CastingName::Casualty,
            CastingOption::Buyback(_) | CastingOption::BuybackParts { .. } => CastingName::Buyback,
            CastingOption::Entwine { .. } => CastingName::Entwine,
            CastingOption::Multikicker(_) => CastingName::Multikicker,
            CastingOption::Aftermath => CastingName::Aftermath,
            CastingOption::Gift => CastingName::Gift,
            CastingOption::Squad(_) | CastingOption::SquadCost(_) => CastingName::Squad,
            CastingOption::Conspire => CastingName::Conspire,
            CastingOption::Evidence(_) => CastingName::Evidence,
            CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_) => CastingName::Teamwork,
            CastingOption::Additional {
                parts: [CostPart::Behold(_) | CostPart::BeholdMany { .. }],
                ..
            }
            | CastingOption::AdditionalForFlash {
                parts: [CostPart::Behold(_) | CostPart::BeholdMany { .. }],
                ..
            } => CastingName::Behold,
            CastingOption::Additional { .. }
            | CastingOption::AdditionalForFlash { .. }
            | CastingOption::FlashUntilCleanup
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Assist
            | CastingOption::RemoveCountersForReduction { .. }
            // The numbers are asked during the cast, so no way of casting names it.
            | CastingOption::Repeated(_) => CastingName::Additional,
            CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } => {
                match keyword {
                    CostKeyword::Spectacle => CastingName::Spectacle,
                    CostKeyword::Surge => CastingName::Surge,
                    CostKeyword::WebSlinging => CastingName::WebSlinging,
                    CostKeyword::Sneak => CastingName::Sneak,
                    CostKeyword::JumpStart => CastingName::JumpStart,
                    CostKeyword::Mayhem => CastingName::Mayhem,
                    CostKeyword::Freerunning => CastingName::Freerunning,
                    CostKeyword::Prowl => CastingName::Prowl,
                    CostKeyword::BeamMeUp { .. } => CastingName::BeamMeUp,
                }
            }
        }
    }
}

/// A casting option chosen for a spell, with the mana part of its cost in Oracle notation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CastingCost {
    pub kind: CastingName,
    /// Empty for an option with no mana payment, such as exiling a card for evoke. For a
    /// promised gift, the gift as the card names it: "a Food". For a cost that beholds, what it
    /// beholds: "a Dragon".
    /// A fixed graveyard payment names its cards here, one card per line.
    pub mana: String,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// The viewer's decision, its candidates in the order a [`CandidateIndex`] counts them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionView {
    /// What an answer names.
    pub id: DecisionId,
    pub kind: Kind,
    pub candidates: Vec<CandidateView>,
    /// The spell or ability whose resolution asks this, if one does. It has left the stack
    /// list by then, as the first step of resolving it
    /// ([CR 608.2](https://yawgatog.com/resources/magic-rules/#R6082)): "If the object that's
    /// resolving is an instant spell, a sorcery spell, or an ability, its resolution may involve
    /// several steps." A resolving spell's card is still among the objects, on the stack.
    pub resolving: Option<StackItem>,
    /// How many entries of the stack list are above [`Self::resolving`]: the spells cast while
    /// it resolves, which are put on the stack on top of it
    /// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub resolving_above: u32,
    /// The prompt the decision's pick belongs to: its shape and purpose, the record's
    /// parameters and its words.
    pub prompt: Box<PromptView>,
    /// For a priority decision, where passing takes the viewer, for the pass button.
    pub pass_to: Option<PassTo>,
    /// For a priority where passing stops the viewer again in this step (the top of the stack
    /// resolving, or combat damage), where the `pass_on` command takes them instead: on to
    /// their next stop in a later step, unless the opponent does something first.
    pub pass_on: Option<PassTo>,
    /// The card the decision is for: the spell or ability resolving, or else the one on top of
    /// the stack (which a target, an X or a payment is chosen for); the attacker whose combat
    /// damage is divided; the land asking for life. None for priority and the other combat
    /// declarations.
    pub source: Option<ObjectId>,
    /// The session halts the viewer here: a priority where passing is all they can do,
    /// which the engine would pass for them, offered under the smart stops at the start of
    /// their own precombat main phase (an end-turn button), so their turn never ends unseen.
    pub halt: bool,
    /// The decision is part of a spell the viewer is casting or an ability they are
    /// activating from their priority, whose costs are not yet paid: the `cancel` command
    /// takes it back.
    pub cancellable: bool,
    /// How many of the viewer's answers the `undo` command can take back, latest first, across
    /// the opponent's decisions and turns. Automatic cast follow-ups go back with the preceding
    /// answer. Zero with nothing to take back.
    pub undo: u16,
    /// How many of the viewer's answers stand before this decision, counting those too old
    /// to take back: its place among them, the same whenever an undo comes back to it, which
    /// the UI marks its log by.
    pub undo_depth: u32,
    /// At a priority, each card in the viewer's hand they may neither cast nor play as a land,
    /// and why: what the UI says of one a click finds nothing to do with.
    pub refused: Vec<Refused>,
    /// The player the decision belongs to, when that is not the viewer: the viewer controls
    /// them this turn and makes their decisions ([CR 724.5]): "While controlling another
    /// player, a player makes all choices and decisions the controlled player is allowed to
    /// make or is told to make by the rules or by any objects."
    ///
    /// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acting_for: Option<Side>,
    /// At a priority, the shortcuts the viewer may start here: loops of their cards the
    /// session would repeat for them, each with a button that the `shortcut` command answers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shortcuts: Vec<ShortcutOffer>,
}

/// A shortcut the viewer may propose at their open priority decision: a loop the session
/// plays for them as real casts, activations and resolutions, iteration after iteration.
/// A loop's proposal names how many times it repeats ([CR 733.2a]): "This
/// sequence may be a non-repetitive series of choices, a loop that repeats a specified
/// number of times, multiple loops, or nested loops".
///
/// [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutOffer {
    /// Which of the game's shortcuts this is, what the `propose_shortcut` command names.
    pub offer: u16,
    /// The card the loop repeats, which the button names.
    pub card: String,
    /// One or two sentences on what one iteration does and what it nets.
    #[serde(default)]
    pub summary: String,
    pub outcome: ShortcutRun,
    /// The choices the proposer makes for the whole run, in the order the request's `picks`
    /// answers them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<OptionView>,
    /// The opponents the proposer may choose among, as the proposer sees them, in turn order
    /// after the proposer, the first the default: where the shortcut picks an opponent and
    /// the proposer has more than one; empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opponents: Vec<Side>,
}

/// A choice of a [`ShortcutOffer`]: its alternatives, the first the default.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionView {
    pub label: String,
    pub alternatives: Vec<AlternativeView>,
}

/// One alternative of an [`OptionView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlternativeView {
    pub label: String,
    /// Whether the loop reaches its outcome with this alternative, as the session's trial
    /// run on a copy of the game found.
    pub works: bool,
}

/// A shortcut one player proposed, as each player sees it while the others answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalView {
    /// What the `respond_shortcut` and `cancel_proposal` commands name.
    pub proposal: u32,
    /// The player who proposed it, as the viewer sees them.
    pub proposer: Side,
    /// The card the loop repeats.
    pub card: String,
    /// One or two sentences on what one iteration does and what it nets.
    pub summary: String,
    /// How many iterations; none for a loop that runs until someone wins.
    pub count: Option<u32>,
    /// The labels of the alternatives the proposer chose, one for each of the offer's options.
    pub picks: Vec<String>,
}

/// A player's answer to a shortcut another proposed. [CR 733.2b]: "Each other player, in turn
/// order starting after the player who suggested the shortcut, may either accept the proposed
/// sequence, or shorten it by naming a place where they will make a game choice that's
/// different than what's been proposed."
///
/// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShortcutResponse {
    /// Accept the proposed sequence as it is.
    Accept,
    /// Shorten it: the player will make a different choice in this iteration, counted from 1.
    RespondAt(u32),
}

/// How long a [`ShortcutOffer`] runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ShortcutRun {
    /// Until the game ends with the viewer winning.
    Win,
    /// As many iterations as the viewer chooses, from 1 to `max`, starting at `default`.
    Times { default: u32, max: u32 },
}

/// A card in the viewer's hand they may neither cast nor play as a land now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Refused {
    pub slot: ObjectId,
    pub reason: RefusalView,
}

/// Why a card can't be played ([`Refusal`](vellum_engine::Refusal)), by public slot: the first rule its most nearly
/// legal way of being played breaks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RefusalView {
    /// Only at sorcery speed, which it is not. `by`: the opponent's permanent limiting the
    /// viewer to sorcery speed, as Teferi, Time Raveler does, if the card could be cast now
    /// but for it.
    Timing { by: Option<ObjectId> },
    /// A land, and the viewer has played their land this turn.
    LandPlayed,
    /// Its mana cost can't be paid.
    Mana,
    /// Another of its costs, such as a card to exile, can't be paid.
    Cost,
    /// A target it requires can't be chosen.
    Target,
    /// The creature is tapped, so it can't attack.
    Tapped,
    /// The creature has summoning sickness without haste, so it can't attack.
    SummoningSickness,
    /// A rule forbids the creature from attacking.
    CantAttack { by: Option<ObjectId> },
    /// A rule forbids the creature from blocking.
    CantBlock { by: Option<ObjectId> },
    /// A rule forbids the creature from attacking unless the defending player controls a
    /// permanent of `subtype`.
    DefenderNeeds { subtype: String },
}

impl RefusalView {
    /// Whether this refusal explains why a creature can't attack rather than why a card can't
    /// be played.
    #[must_use]
    pub fn is_attack(&self) -> bool {
        matches!(
            self,
            Self::Tapped
                | Self::SummoningSickness
                | Self::CantAttack { .. }
                | Self::DefenderNeeds { .. }
        )
    }
}

/// Where passing priority takes the viewer if the other player passes too ([`NextStop`](vellum_engine::NextStop)).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PassTo {
    /// The top of the stack resolves.
    Resolve,
    /// Combat damage is dealt.
    CombatDamage,
    /// The viewer next gets priority, or declares attackers, in this step of the turn.
    Step { step: Step },
    /// The turn ends.
    NextTurn,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateView {
    /// A short English description, such as "Cast Mana Drain".
    pub label: Msg,
    pub option: Candidate,
    /// For a candidate that casts a spell or activates an ability, or answers its X or its
    /// payment plan: each way the cast can then be paid, with what it taps. None otherwise.
    pub payments: Vec<Payment>,
    /// For a candidate that declares a blocker: the attackers it may block, by slot, one of
    /// each set of interchangeable attackers (architecture §7.2). None otherwise.
    pub blocks: Vec<ObjectId>,
    /// For a candidate that activates an ability of the object's own face, or puts a waiting
    /// trigger on the stack: how many paragraphs of its face's text say abilities of its kind
    /// (activated, mana abilities among them, or triggered) before the one that says it, as
    /// [`StackItem::Ability`]'s `nth` counts them, so the UI finds the ability's paragraph.
    pub nth: Option<u8>,
    /// For a candidate that activates an ability or puts a waiting trigger on the stack: the
    /// ability's rules text when its activation cost differs or there is no printed paragraph,
    /// as [`StackItem::Ability`]'s `text` shows for an unprinted ability. For a face-up turn
    /// for its morph cost: the morph line, as "Morph {2}{W}{W}". For a cast with a face whose
    /// alternative cost is also offered: the face's text if an alternative cost paragraph
    /// is omitted from this choice, as is a morph, megamorph or disguise line. None otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// For a candidate that announces one or more targets: what the first of them may be, one
    /// of each set of interchangeable objects (§7.2), so the UI can take the count and the
    /// target as one pick. None otherwise.
    pub targets: Vec<TargetRef>,
}

/// One way a cast or activation is paid, found by playing it out on a copy of the game: the
/// value of X and the payment plan it takes, where the cast asks for them, and the permanents
/// it taps. A cast with an X has one payment for each value of X, by its default plan; a cast
/// with no X has one for each plan it offers, the default first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub x: Option<u64>,
    /// The index of the payment plan among those the cast offers (they differ in what they
    /// consume or leave floating, architecture §10).
    pub plan: Option<u16>,
    /// Permanents, by slot.
    pub taps: Vec<ObjectId>,
    /// For a payment at a value of X: the total mana cost that value makes, as Oracle text
    /// writes costs, so the UI can say what each X costs.
    pub cost: Option<String>,
}

/// What a candidate does, by public slot (architecture §7.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Candidate {
    /// The object in this slot, for a decision among objects.
    Object {
        slot: ObjectId,
    },
    Pass,
    /// Play the card in `slot` as a land, with its first face that is a land, or with `face` where
    /// that is a further one: a modal double-faced card may have two.
    PlayLand {
        slot: ObjectId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        face: Option<u8>,
    },
    Play,
    Draw,
    Keep,
    Mulligan,
    /// The third choice of the keep-or-mulligan decision in a shared-deck game: reveal the hand
    /// and take a mulligan that costs no card. It is offered only when the hand qualifies.
    FreeMulligan,
    /// The waiting triggered ability at `index`, from the object in `source`: its face's
    /// `ability`th, by which a later decision's candidates (each index shifts as triggers go
    /// onto the stack) still name it.
    Trigger {
        index: u16,
        source: Option<ObjectId>,
        ability: u8,
    },
    Yes,
    No,
    Done,
    Attack {
        slot: ObjectId,
    },
    /// Attack with the creature in `slot` and every other creature interchangeable with it, such
    /// as stacked tokens.
    AttackAll {
        slot: ObjectId,
    },
    /// Attack the planeswalker or battle in `planeswalker`, or the defending player.
    Defender {
        planeswalker: Option<ObjectId>,
    },
    Block {
        slot: ObjectId,
    },
    Lethal {
        slot: ObjectId,
    },
    /// Cast with face `face` up, paying the face's casting options at the indices in `costs`.
    Cast {
        slot: ObjectId,
        face: u8,
        costs: Vec<u8>,
        /// The chosen casting options, including a permission's flashback cost.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        casting_costs: Vec<CastingCost>,
        /// The mana on this choice's face when the captions name individual costs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total_mana: Option<String>,
        /// For a cast without paying the mana cost that a rule gives: paying the mana cost
        /// instead could not change what the spell does, because its cost has no {X} and it
        /// reads nothing about the mana spent on it. The way of the same face that pays is
        /// then not offered.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        pays_nothing_more: bool,
    },
    /// The ability at index `ability` among the object's own, when `granted` among those
    /// other objects grant it, or, with `merged`, among those of the face of the card at
    /// that place under a merged permanent, counting from the top of the pile down.
    Activate {
        slot: ObjectId,
        ability: u8,
        granted: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        merged: Option<u8>,
    },
    Mana {
        slot: ObjectId,
        color: Mana,
    },
    Pool {
        color: Mana,
    },
    /// Pay `life` life for one mana of `color`, as an effect lets the player do whenever they could
    /// activate a mana ability.
    PayLifeForMana {
        life: u8,
        color: Mana,
    },
    Number {
        n: u64,
    },
    Plan {
        index: u16,
    },
    Player {
        player: Side,
    },
    /// The activated or triggered ability at `place` on the stack, counted from the bottom
    /// as the view's stack lists it, as a target.
    Ability {
        place: u16,
    },
    /// Turn the face-down permanent in `slot` face up, paying its card's mana cost.
    TurnFaceUp {
        slot: ObjectId,
    },
    /// Pay the mana cost of the locked half `door` of the Room in `slot` to unlock it.
    /// With [`Purpose::Door`](vellum_card::Purpose::Door) an effect unlocks it, for nothing.
    Unlock {
        slot: ObjectId,
        door: DoorSide,
    },
    /// Plot the card in `slot`, on top of the player's library, for its mana cost.
    PlotTop {
        slot: ObjectId,
    },
    /// Lock the unlocked half `door` of the Room in `slot`, as an effect does.
    Lock {
        slot: ObjectId,
        door: DoorSide,
    },
    /// Pay {3} to put the player's revealed companion from outside the game into their hand.
    Companion,
    /// Pay to stop a delayed triggered ability from triggering: the one at place `index` among the
    /// game's waiting ones. The candidate's label names its card and its cost.
    CancelDelayed {
        index: u16,
    },
    /// Pay to end a continuous effect: the one whose mark is at place `index` among the game's
    /// effects. The candidate's label names its card and its cost.
    EndEffect {
        index: u16,
    },
}
