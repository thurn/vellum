//! The results of running a scenario, including the decisions in its trace.

use std::collections::BTreeMap;

use serde::Serialize;
use vellum_engine::card::{ManaColor, Purpose};
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario_types::SnapshotRef;

use crate::{Action, Pick, json};

/// Why a scenario failed: at which action, and what went wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub scenario: &'static str,
    /// The index of the failing action, or `None` for the setup.
    pub action: Option<usize>,
    pub message: String,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.action {
            Some(i) => write!(f, "{}: action {i}: {}", self.scenario, self.message),
            None => write!(f, "{}: setup: {}", self.scenario, self.message),
        }
    }
}

impl std::error::Error for Failure {}

/// A permanent by its place in a player's starting battlefield list. Unlike a snapshot
/// index, this still names the same copy after another one leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SetupSource {
    #[serde(serialize_with = "json::seat")]
    pub player: Seat,
    pub index: usize,
}

/// Where the game stood when an action began, as Vellum played it: the turn, the step, the
/// open decision and the stack, with the coin flips, taps and forced answers on the way. Oracles
/// script by turn and step rather than by decision, so the exporters place each action with
/// this (§17.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the flags describe separate facts in the exported trace"
)]
pub struct Position {
    /// Which game these turn and step numbers belong to.
    #[serde(skip_serializing_if = "is_main_game")]
    pub subgame_depth: usize,
    pub turn: u16,
    #[serde(serialize_with = "json::variant")]
    pub step: TurnStep,
    #[serde(serialize_with = "json::seat")]
    pub active: Seat,
    /// Who answers the open decision, and what; both `None` once the game is over.
    #[serde(serialize_with = "json::optional_seat")]
    pub decider: Option<Seat>,
    /// The player the open decision belongs to, when `decider` answers it for them because
    /// `decider` controls them this turn ([CR 724.5]): "While controlling another player, a
    /// player makes all choices and decisions the controlled player is allowed to make or is
    /// told to make by the rules or by any objects." A scenario's actions name the player who
    /// answers, but an oracle scripts each choice as the controlled player's own.
    ///
    /// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
    #[serde(
        serialize_with = "json::optional_seat",
        skip_serializing_if = "Option::is_none"
    )]
    pub decides_for: Option<Seat>,
    /// Whether `decider` answers it because the spell that resolves gives them control of the player
    /// while it does ([`vellum_card::ControlSpan::ThatSpellResolving`]). Then an oracle asks the
    /// controlled player themselves, in a library search too.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub commanded: bool,
    #[serde(serialize_with = "json::optional_variant")]
    pub kind: Option<DecisionKind>,
    /// What the open decision's prompt is for, by its name ([`Purpose::name`]): a kind says
    /// only the form of the answer, and an oracle asks a cost's picks, say, unlike an
    /// effect's.
    #[serde(serialize_with = "json::optional_purpose")]
    pub purpose: Option<Purpose>,
    /// The open decision is soulbond's pick of the creature that just entered, which an
    /// oracle may ask as a yes or no alone ([`Purpose::Pair`] with a count of 1).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pairs_entering: bool,
    /// The only object offered for a payment that an affirmative answer takes automatically.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sole_unless_candidate: Option<&'static str>,
    /// The two objects offered at a choice of one of two permanents: where every one is chosen in
    /// turn, the engine takes the other unasked, and an oracle that takes them as one choice must
    /// still name it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_of_two: Option<[&'static str; 2]>,
    /// At a choice of a permanent to sacrifice or a card to discard
    /// ([`Purpose::SacrificeOrDiscard`]), or of one of a player's own objects to exile
    /// ([`vellum_card::Prompt::exile_one_of_own`]), what is offered: an oracle asks which of them to
    /// do, or from which zone, before it asks for the object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gives_up: Option<GivesUp>,
    /// At a choice of which kind of counter to remove next ([`Purpose::RemoveCounterKind`]), the
    /// number that picks each kind offered and the kind's name: an oracle asks by name, or about
    /// each kind in turn.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub counter_kinds: Vec<(u64, String)>,
    /// At a pick of a resolving effect's discard of the player's whole hand, how many cards
    /// are left: Vellum asks the order of the picks, and an oracle may discard the hand without
    /// asking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discards_hand: Option<u16>,
    /// Each seat and card name that a partial random discard so far could have taken. An
    /// oracle makes its own pick, so it may no longer hold a card these name.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub random_discards: Vec<(usize, &'static str)>,
    /// At a choice of what to behold among cards in hand and permanents, the cards in hand: an
    /// oracle asks first which of the two it is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub behold_hand: Vec<&'static str>,
    /// At a choice of one of several objects to behold, the permanents offered: an oracle asks for
    /// those first, and then for the cards in hand.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub behold_permanents: Vec<&'static str>,
    /// The maximum number of cards in a distinct-type pick. Reaching it ends the pick
    /// without a Done answer, even if another prompt of the same purpose follows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_by_type_limit: Option<u8>,
    /// How many cards still go to hand in the first half of a library arrangement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_picks_remaining: Option<u16>,
    /// At the untap step's question of which permanents stay tapped
    /// ([`Purpose::KeepTapped`]), how many permanents it is about, those kept so far among
    /// them: an oracle asks of each in turn whether it untaps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_tapped: Option<u16>,
    /// The types offered by one category of a choice about permanents to keep.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keep_by_type_category: Vec<&'static str>,
    /// The cards looked at by surveil, with duplicates. `XMage` asks for the
    /// bottommost card left on top first, which Vellum places without asking.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub surveil_look: Vec<&'static str>,
    /// The maximum number of modes the open modal spell allows when cast.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode_max: Option<u8>,
    /// At the number of targets of an ability that allows "up to that many"
    /// (`TargetSpec::up_to_carried`), that many: an oracle asks for more targets until it has
    /// them, and asks for none where it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_most: Option<u16>,
    /// The additional mana costs of a costed prompt's modes, in printed order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mode_costs: Vec<String>,
    /// The pawprints of the modes of a spell that chooses them within a budget, in printed order.
    /// The budget is then `mode_max`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mode_pawprints: Vec<u8>,
    /// At a choice among modes "that haven't been chosen", the printed places of those that have
    /// been and are not offered.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub modes_gone: Vec<u8>,
    /// At a choice an oracle asks in its own words, what is offered: the doors of a door
    /// question, or the branches of a "[do this] or [do that]".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer: Option<Offer>,
    /// At a choice of any number of objects ("exile any number of creatures you control"), how
    /// many are offered. It falls with each pick of one choice, so a number that did not fall
    /// means the pick before ended its choice and this one is new.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choice_size: Option<u16>,
    /// The number of mana colors still to choose for the resolving instruction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_choices_remaining: Option<u8>,
    /// Which same-named permanent supplied the chosen ability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<SetupSource>,
    /// Which permanent the target answer chose when its public name alone is ambiguous.
    #[serde(
        serialize_with = "json::optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_ref: Option<SnapshotRef>,
    /// The color picked when a convoking creature could pay more than one color.
    #[serde(
        serialize_with = "json::optional_variant",
        skip_serializing_if = "Option::is_none"
    )]
    pub convoke_color: Option<ManaColor>,
    /// The color mask of the hybrid symbol chosen for convoke.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub convoke_pair: Option<u8>,
    /// Whether the open decision chooses objects that pay a spell or ability cost.
    pub paying_objects: bool,
    /// Whether the open decision divides an amount while casting or activating.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub dividing_before_payment: bool,
    /// The source zone of the spell or land this position is about to play.
    #[serde(
        serialize_with = "json::optional_variant",
        skip_serializing_if = "Option::is_none"
    )]
    pub cast_from: Option<Zone>,
    /// The owner of the card that a cast offer takes, where the offer also has a card of that
    /// name that another player owns, so that an oracle takes the same one.
    #[serde(
        serialize_with = "json::optional_seat",
        skip_serializing_if = "Option::is_none"
    )]
    pub cast_owner: Option<Seat>,
    /// The current exact combat damage assignment, when there is a choice of amounts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_choice: Option<DamageChoice>,
    /// The shares the open damage division applies if its controller chooses Done.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_split: Option<DamageSplit>,
    /// How many actual cards each player has in their graveyard, one entry per seat.
    pub graveyard_cards: Vec<usize>,
    /// Bottom first.
    pub stack: Vec<StackItem>,
    /// Whether the open decision chooses what an entering permanent copies.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub enter_as_copy: bool,
    /// At the question of a new target for a copy of a spell, the target the copy has now,
    /// which Vellum offers first ([CR 707.10c]): "The player may leave any number of the targets
    /// unchanged". An oracle asks whether to change it before it asks for the new one.
    ///
    /// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
    #[serde(serialize_with = "json::optional_pick")]
    pub kept: Option<Pick>,
    /// The coin flips since the previous action began, in order, so that an oracle can
    /// replay Vellum's seeded results with its own.
    pub flips: Vec<CoinFlip>,
    /// The die rolls since the previous action began, in order, so that an oracle can replay
    /// Vellum's results with its own.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rolls: Vec<DieRoll>,
    /// The single random target of the activation that just finished. The position's one roll
    /// chose that target rather than rolling a die.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub random_activation: Option<RandomActivation>,
    /// The permanents that became tapped since the previous action began, by name: among
    /// them the mana sources a payment tapped, which an oracle may choose differently.
    pub taps: Vec<&'static str>,
    /// Nonempty mana pools by seat, in WUBRGC order. Together with the taps, the pools
    /// before and after a payment tell an oracle which colors paid the generic cost.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pools: Vec<(usize, [u64; 6])>,
    /// The mana that permanents and spells made since the previous action began, in order:
    /// which kind each made, and whether it is restricted mana. An oracle asks the color a
    /// source of several makes and which of its mana abilities to activate.
    pub mana: Vec<ManaMade>,
    /// The counters put on permanents since the previous action began, by name, so that the
    /// order of slots does not show. An oracle asks for each share of counters that an effect
    /// distributes, and Vellum asks for no share that has only one possible size.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub counters: Vec<CountersPut>,
    /// How the mana abilities of tapped sources paid their own activation costs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tap_payments: Vec<ManaTapPayment>,
    /// The questions with one answer since the previous action began, which Vellum answers
    /// without asking and an oracle may ask.
    pub forced: Vec<Forced>,
    /// Complete looks put into hand without a choice since the previous action began.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub automatic_takes: Vec<AutomaticTake>,
    /// The cards that have flashback here, by name, as a Snapcaster Mage grants it: an oracle
    /// casts them with their flashback ability, which a permission to cast a card from its
    /// graveyard is not.
    pub flashback: Vec<&'static str>,
    /// The flashback cost of each of [`Position::flashback`] whose cost is not its card's mana
    /// cost, as Iroh, Grand Lotus gives Lesson cards flashback {1}: an oracle's ability says it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub flashback_costs: Vec<(&'static str, String)>,
    /// The permanents here whose name an effect set, by their cards' names, each with the name it
    /// has now (CR 612.8): an oracle names them so.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub renamed: Vec<(&'static str, &'static str)>,
    /// The face-down permanents here, by their cards' names: an oracle names them otherwise,
    /// as they have no name (CR 708.2a).
    pub face_down: Vec<&'static str>,
    /// Face-down permanents that were cast as morphs or that an effect turned or returned face
    /// down, so that they turn up for their morph cost alone, by their cards' names.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub morphed: Vec<&'static str>,
    /// How many creatures each player controls here, by seat: whether an effect that counts
    /// them, as overloaded Winds of Abandon's searches, does anything, where an oracle asks
    /// regardless of the count.
    pub creatures: Vec<u8>,
    /// At a choice of blockers, each creature on the battlefield: whether it has trample now,
    /// which another permanent may grant, and the damage that is lethal to it now, its
    /// toughness less the damage marked on it. An oracle that asks how a blocked trampler
    /// divides its damage gets the blocker lethal damage from here. A creature with no power
    /// assigns no combat damage (CR 510.1a), so an oracle asks nothing of it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub combatants: Vec<Combatant>,
}

/// A creature's combat facts at a choice of blockers ([`Position::combatants`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Combatant {
    pub card: &'static str,
    pub trample: bool,
    pub power: i64,
    pub lethal: i64,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde requires a reference
fn is_main_game(depth: &usize) -> bool {
    *depth == 0
}

/// The source, the creature being assigned a share, and the damage still to assign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageChoice {
    pub source: &'static str,
    pub recipient: &'static str,
    pub remaining: u32,
    pub recipients: u32,
}

/// The damage a creature assigns to each creature it blocks or is blocked by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DamageSplit {
    pub source: &'static str,
    pub shares: Vec<(&'static str, u64)>,
}

/// What a resolving ability's choice offers ([CR 608.2d]): "If an effect of a spell or
/// ability offers any choices other than choices already made as part of casting the spell,
/// activating the ability, or otherwise putting the spell or ability on the stack, the player
/// announces these while applying the effect."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Offer {
    /// How many choices are offered, excluding the option to decline.
    pub count: u16,
    /// Whether declining is an answer alongside the instructions.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// The doors offered, at a door question.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub doors: Vec<DoorOffer>,
}

/// One door a door question offers: a Room has a left and a right half, and an effect locks an
/// unlocked one or unlocks a locked one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DoorOffer {
    /// The Room by name.
    pub card: &'static str,
    /// The half by name.
    pub door: &'static str,
    /// Whether this option locks the door rather than unlocks it.
    pub lock: bool,
}

/// One mana that a permanent or a spell made ([CR 106.4]): "When an effect instructs a player
/// to add mana, that mana goes into a player's mana pool."
///
/// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaMade {
    /// The source by name.
    pub source: &'static str,
    /// Index into the position's taps, to distinguish identically named sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tap: Option<usize>,
    #[serde(serialize_with = "json::variant")]
    pub color: ManaColor,
    pub amount: u8,
    /// Whether the mana remembers a restriction on what it may be spent on ([CR 106.6]):
    /// "Some spells or abilities that produce mana restrict how that mana can be spent".
    ///
    /// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
    pub restricted: bool,
}

/// The counters that one permanent got at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CountersPut {
    /// The permanent by name.
    pub card: &'static str,
    pub count: u32,
}

/// The mana spent on a mana ability, indexed by the tap that paid its other cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ManaTapPayment {
    pub tap: usize,
    pub spent: [u32; 6],
}

/// A question with one answer, as the answer a scenario would script, what its prompt was
/// for, and the turn and step it came in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Forced {
    pub turn: u16,
    #[serde(serialize_with = "json::variant")]
    pub step: TurnStep,
    #[serde(serialize_with = "json::purpose")]
    pub purpose: Purpose,
    /// The damage shares when the runner completes a division silently.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_split: Option<DamageSplit>,
    /// Which same-named permanent supplied the chosen ability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<SetupSource>,
    /// Which permanent the target answer chose when its public name alone is ambiguous.
    #[serde(
        serialize_with = "json::optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_ref: Option<SnapshotRef>,
    /// The color picked when a convoking creature could pay more than one color.
    #[serde(
        serialize_with = "json::optional_variant",
        skip_serializing_if = "Option::is_none"
    )]
    pub convoke_color: Option<ManaColor>,
    /// The color mask of the hybrid symbol chosen for convoke.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub convoke_pair: Option<u8>,
    /// Whether the forced answer declines an entry copy with no candidates.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub enter_as_copy: bool,
    /// The maximum number of modes the modal spell allows when this forced pick is made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode_max: Option<u8>,
    /// At the number of targets of an ability that allows "up to that many"
    /// (`TargetSpec::up_to_carried`), that many: an oracle asks for more targets until it has
    /// them, and asks for none where it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_most: Option<u16>,
    /// The additional mana cost of a mode the runner picked without asking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode_cost: Option<String>,
    /// At a choice among modes "that haven't been chosen", the printed places of those that have
    /// been and are not offered.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub modes_gone: Vec<u8>,
    /// The resolving face for a forced keep choice. The spell may have left the stack by
    /// the time an oracle exporter sees the answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_by_type_source: Option<&'static str>,
    /// The player the question belongs to, when the answer's player answers it for them
    /// ([`Position::decides_for`]).
    #[serde(
        serialize_with = "json::optional_seat",
        skip_serializing_if = "Option::is_none"
    )]
    pub decides_for: Option<Seat>,
    /// [`Position::commanded`] of the question.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub commanded: bool,
    #[serde(flatten, with = "json::ActionDef")]
    pub answer: Action,
}

/// A coin flip ([CR 705.2](https://yawgatog.com/resources/magic-rules/#R7052)): "If the call
/// matches the result, the player wins the flip."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CoinFlip {
    #[serde(serialize_with = "json::seat")]
    pub player: Seat,
    pub won: bool,
}

/// A die roll (see [CR 706.2](https://yawgatog.com/resources/magic-rules/#R7062)): `player`
/// rolled a die with `sides` faces and it came up `result`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DieRoll {
    #[serde(serialize_with = "json::seat")]
    pub player: Seat,
    pub sides: u8,
    pub result: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RandomActivation {
    pub source: &'static str,
    #[serde(serialize_with = "json::seat")]
    pub player: Seat,
    pub target: RandomTarget,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind")]
pub enum RandomTarget {
    Player {
        #[serde(serialize_with = "json::seat")]
        player: Seat,
    },
    Permanent {
        #[serde(with = "json::SnapshotRefDef")]
        object: SnapshotRef,
    },
}

/// A resolving effect put every card it looked at into the player's hand without a pick.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AutomaticTake {
    pub source: &'static str,
    #[serde(serialize_with = "json::seat")]
    pub player: Seat,
    pub cards: Vec<&'static str>,
    /// How many of the position's forced answers preceded the take.
    pub after_forced: usize,
}

/// What a choice of a sacrifice or a discard offers, or of one of a player's own objects to
/// exile ([`Position::gives_up`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GivesUp {
    /// The permanents that may be sacrificed, or exiled.
    pub permanents: Vec<&'static str>,
    /// The cards in hand that may be discarded, or exiled.
    pub cards: Vec<&'static str>,
    /// The cards in the graveyard that may be exiled.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub graveyard: Vec<&'static str>,
    /// For an exile, each name offered with the zone that a pick of that name takes (ordered by
    /// zone rank rather than slot numbering).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub picked_from: BTreeMap<&'static str, &'static str>,
    /// How many picks are left, this one among them.
    pub left: u16,
}

/// A spell or ability on the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StackItem {
    /// The spell's name, or the name of the ability's source.
    pub name: &'static str,
    pub spell: bool,
    #[serde(serialize_with = "json::seat")]
    pub controller: Seat,
    /// The X of an ability whose cost settles it ([`vellum_card::Ability::x_from_cost`]), which
    /// `XMage` asks for as a number, once it is settled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_x: Option<u64>,
}
