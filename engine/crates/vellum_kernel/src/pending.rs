//! The open question of a machine step, a spell being cast and a paused resolution
//! (architecture §7.3), with the mutators that open and settle it (the crate's contract,
//! "Mutators"). Its payloads are records: the rules build one and hand it over whole.
//!
//! Implements: none. Stores game actions and resolutions that are waiting for a decision.

use vellum_card::{FaceIx, ManaCost};

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, PaymentCost, Small};
use crate::player_set::PlayerSet;
#[cfg(doc)]
use crate::state::State;

/// The step a spell's casting or an ability's activation has reached
/// (see CR 601.2 and see CR 602.2). The spell or ability is already on top of the stack.
/// Each step carries the data it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastStep<L: Layout = Small> {
    /// Announcing the value of X (see CR 601.2b).
    X,
    /// Choosing how many of the cost's Phyrexian symbols are paid with 2 life each rather than
    /// with mana (see CR 107.4f and see CR 601.2f), in a game whose cards have them.
    Phyrexian,
    /// Choosing how many symbols of a color are paid with 2 life each under a rule change
    /// ([`vellum_card::Governed::LifeForMana`]), once the total cost is determined and before
    /// any of it is paid (see CR 601.2h).
    ColorForLife,
    /// Choosing how many times to pay 2 life so that the spell costs as many fewer symbols of
    /// `color`, as permanents that say so let its caster ([`vellum_card::Governed::LifeForLess`],
    /// see CR 118.8). Asked once for each such color, before [`CastStep::ColorForLife`].
    LifeForLess { color: vellum_card::ManaColor },
    /// Announcing how many targets to choose for the current spec (see CR 601.2c).
    TargetCount,
    /// Choosing which opponent chooses a target "of an opponent's choice"
    /// ([`vellum_card::TargetSpec::chosen_by_opponent`], see CR 601.2c).
    TargetChooser,
    /// An opponent of the caster choosing the one target of the current spec (see CR 601.2c).
    /// The casting stays the caster's.
    OpponentTarget(Seat),
    /// Choosing the targets of the current spec (see CR 601.2c), of which `left` are still to
    /// choose.
    Target { left: u8 },
    /// Choosing among payment plans that differ in their consequences
    /// (see CR 601.2g and see CR 601.2h).
    Plan,
    /// Paying mana one source at a time, under the `manual_mana` profile: `remaining` is what
    /// is still to pay.
    Manual { remaining: PaymentCost<L> },
    /// Paying one part of the cost with objects its player chooses, one at a time.
    Objects(PayingObjects<L>),
    /// Ordering the cards a graveyard-to-bottom cost just put on the bottom of its payer's
    /// library, one pick at a time from top to bottom (see CR 401.4). `part` is the cost part
    /// just paid, and `cards` are the cards still to order.
    ArrangeBottom { part: u8, cards: Bitboard<L::Slot> },
    /// Activating the outlet mana ability `ability` of the permanent in `slot` in the middle
    /// of the payment (see CR 605.3a): an outlet's cost sacrifices or taps a permanent its
    /// controller chooses, one at a time. While `paid` holds fewer permanents than the cost
    /// takes ([`crate::table::outlet_takes`]) the question is which permanent pays it next;
    /// then it is which color of mana the ability adds.
    Outlet {
        slot: L::Slot,
        ability: vellum_card::ObjectAbility,
        paid: OutletPaid<L>,
        payment: OutletPayment<L>,
    },
    /// Announcing the spell's modes (see CR 601.2b).
    Modes(vellum_card::ModePicks),
    /// Announcing the next target's share, with `remaining` points or counters still to give
    /// (see CR 601.2d).
    Divide {
        place: crate::state::TargetPlace,
        remaining: L::Count,
        most: L::Count,
    },
    /// Choosing the total to divide among the targets from `place`, of at most `most`, before
    /// its shares ("distribute up to that many", see CR 601.2d).
    DivideTotal {
        place: crate::state::TargetPlace,
        most: L::Count,
    },
    /// Choosing how many times to pay a spell's replicate cost as an additional cost
    /// (see CR 702.56a and see CR 601.2b), in a game whose cards have replicate.
    Replicate { most: L::Count },
    /// Choosing how much extra mana to pay as an additional cost for additional counters on the
    /// entering permanent ([`vellum_card::Governed::PayMoreForCounters`]), with `left` remaining
    /// instances after this one.
    PayMoreForCounters {
        most: L::Count,
        counter: vellum_card::CounterKind,
        left: u8,
    },
    /// Choosing how many times to pay the spell's cost at `index` among those that may be paid any
    /// number of times ([`vellum_card::CastingOption::Repeated`], see CR 601.2b).
    Repeated { most: L::Count, index: u8 },
    /// Choosing how many times to pay a granted replicate cost
    /// ([`vellum_card::Governed::GrantReplicate`]), with `left` remaining instances after this one.
    GrantedReplicate { most: L::Count, left: u8 },
    /// Revealing the cards with splice to splice onto the spell (see CR 702.47a and see
    /// CR 601.2b), in a game whose cards have splice.
    Splice,
    /// Choosing the object whose sacrifice or tap pays the spell's emerge or harmonize cost,
    /// whose mana value or power reduces its total cost (see CR 702.119a and see CR 702.180a),
    /// before the total is determined. Also choosing the permanent whose sacrifice settles the X
    /// of an activated ability ([`vellum_card::Ability::x_from_cost`]), before its targets.
    Reduced,
    /// Choosing which card type the spell is cast from a graveyard as, where a permission for one
    /// of each permanent type ([`vellum_card::Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`]) leaves
    /// several of its types open: before anything else is announced.
    GraveyardType,
    /// Choosing the creature type that a spell's targets must have, as "X target creatures of the
    /// creature type of your choice" says, before those targets (see CR 601.2c).
    TargetType,
    /// Choosing which alternative of a choice of costs to pay, as "blight 2 or pay {1}"
    /// offers, before the total cost is determined (see CR 601.2b and see CR 601.2f), in a game
    /// whose cards have one.
    CostChoice,
    /// Choosing whether the spell uses up an effect that lets mana of any type pay the mana cost of
    /// one spell ([`vellum_card::Governed::SpendAnyTypeForOneSpell`]), once its total cost is known
    /// and before any of it is paid (see CR 601.2h).
    SpendAnyType,
    /// Choosing a plan after a mana ability may have changed what the spell would cost.
    /// The cost was locked in before the ability was activated (see CR 601.2f).
    PlanAfterMana { cost: PaymentCost<L> },
    /// Choosing the opponent promised the spell's gift, as the promise is announced (see
    /// CR 702.174a and see CR 601.2b), in a game with more than one opponent to promise it to.
    Gift,
    /// Choosing how many of the Phyrexian symbols that the granted replicate costs repeat are paid
    /// with life (see CR 107.4f), once every instance has its number of payments.
    GrantedReplicateLife,
    /// Choosing which opponent chooses the mode
    /// ([`vellum_card::Ability::opponent_chooses_mode`], see CR 700.2e).
    ModeChooser,
    /// An opponent of the caster choosing the one mode (see CR 700.2e). The casting stays the
    /// caster's.
    OpponentMode(Seat),
    /// Choosing the player who may help to pay for a spell with assist, or nobody, once its total
    /// cost is known (see CR 702.132a).
    AssistHelper,
    /// The player chosen for assist choosing how much generic mana to pay (see CR 702.132a). The
    /// casting stays the caster's.
    AssistPay(Seat),
    /// Choosing the permanent whose once-a-turn offer of another cost the spell is cast for, where
    /// several permanents have one unused ([`vellum_card::Governed::CastFreeOnceEachTurn`]): before
    /// anything else of the cost is announced (see CR 601.2b).
    Offer,
}

/// The payment to resume after activating a mana ability (see CR 601.2g).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OutletPayment<L: Layout> {
    /// No mana has been spent yet. The plan must cover this entire cost.
    Plan(PaymentCost<L>),
    /// The player has this much left to pay by hand.
    Manual(PaymentCost<L>),
}

impl<L: Layout> OutletPayment<L> {
    pub fn remaining(self) -> PaymentCost<L> {
        match self {
            Self::Plan(cost) | Self::Manual(cost) => cost,
        }
    }
}

/// The next payment decision before a special action can turn a permanent face up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceUpPayment<L: Layout> {
    ChooseCost {
        morph: vellum_card::Cost,
    },
    Mana(ManaCost),
    Objects(PayingObjects<L>),
    /// The value of X in the cost, asked before any of the cost is paid (see CR 107.3d).
    ChooseX,
}

/// Where [`CastStep::Objects`] has got to in paying one part of the cost with objects its
/// player chooses, one at a time (see [CR 601.2h]: "The player pays the total cost.").
///
/// Cards of a graveyard are chosen in graveyard order, bottom first, each above the one
/// before, from position `graveyard_from` up, so each set of cards is one sequence of answers
/// (§7.2).
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PayingObjects<L: Layout = Small> {
    /// The part being paid, counting the cost's parts that are not mana from 0 in the order
    /// printed.
    pub part: u8,
    /// The graveyard position the next pick starts from.
    pub graveyard_from: u8,
    /// The objects chosen so far for a part whose objects all move once the last is chosen:
    /// they stay where they are until then.
    pub chosen: Bitboard<L::Slot>,
    /// What is still to pay, by the part's measure.
    pub left: u8,
}

impl<L: Layout> PayingObjects<L> {
    /// The first question of the part at `part`, with `left` to pay.
    pub fn start(part: u8, left: u8) -> PayingObjects<L> {
        PayingObjects {
            part,
            graveyard_from: 0,
            chosen: Bitboard::EMPTY,
            left,
        }
    }
}

mod asking;
mod before_shuffle;
pub use before_shuffle::BeforeShuffle;
mod casting;
pub use casting::{CastKind, Casting, SpellCast};

mod entry_mask;
pub use entry_mask::EntryMask;
mod resolving;
pub use resolving::{Resolving, hidden_pick_answer, hidden_pick_of};
pub(crate) use resolving::{secret_answer, secret_entry};

/// A player chose to assign lethal combat damage from one creature to another
/// (see CR 510.1c and see CR 510.1d).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LethalAssignment<L: Layout = Small> {
    pub source: L::Slot,
    pub target: L::Slot,
}

/// An exact amount assigned in the current combat damage step. A missing target denotes
/// the player or planeswalker attacked by the source. So does the source itself, which says
/// that the source assigns its damage as though it weren't blocked: no blocker of it has to be
/// assigned lethal damage first, as one of an attacker with trample does.
///
/// A share of no damage with no target says that the source's controller divides its damage among
/// the defending player and creatures they control
/// ([`vellum_card::Assigns::DividedAmongDefendingAndCreatures`]). Its other shares with no target
/// then go to that player, whatever the source attacks. No other share is of no damage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DamageShare<L: Layout = Small> {
    pub source: L::Slot,
    pub target: Option<L::Slot>,
    pub amount: L::Count,
}

/// The exact combat damage division while the current source is still assigning.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DamageDivision<L: Layout = Small> {
    pub source: L::Slot,
    pub done: Bitboard<L::Slot>,
    pub recipients: Bitboard<L::Slot>,
    pub remaining: L::Count,
    pub shares: L::Queue<DamageShare<L>, 32>,
}

impl Copy for DamageDivision<Small> {}

mod color_for_life;
pub use color_for_life::{ColorForLife, DoneAttacking};

/// What the controller of a land being played has answered by the time they are asked about
/// its additional counters ([`Pending::EnterChoosing`]).
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub struct EntryAnswers {
    /// The value chosen, as [`Pending::EnterPayingLife`] has it, if the land asks for one.
    pub chosen: Option<(u8, u8)>,
    /// How many counters have been answered about.
    pub asked: u8,
    /// Bit `n` is set where the answer about the `n`th counter was yes.
    pub yes: u8,
}
mod hash;
mod outlet;
pub use outlet::{
    FirstColors, MOST_OUTLET_CARDS, MOST_OUTLET_COLORS, MOST_OUTLET_PAID, OutletPaid,
};

mod mana_action;
pub use mana_action::{AddedAs, ManaAction, ManaActionStart, ManaProduction, ManaType};

/// How the effect that saves a permanent from destruction is remembered, once its controller has
/// chosen it among several ([`Pending::ReplaceDestruction`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SavedBy<L: Layout = Small> {
    /// A regeneration that nothing is named for.
    #[default]
    Regeneration,
    /// The object with the effect, or whose spell or ability made it.
    Object(L::Slot),
    /// The player a regeneration shield keeps ([`crate::effects::RegenerationRider::player`]), where
    /// shields that one object made keep different players.
    Player(Seat),
}

/// The open question when it belongs to a machine step rather than to priority. Flat, like
/// the rest of the state. Its slots are bare, as [`crate::decision::Opt`]'s are: they are
/// written as the question is asked and read as it is answered, in the same state.
///
/// A new variant goes last and takes the next unused tag in the `Hash` impl below, so that
/// every state the benchmark corpora pin by its hash keeps that hash.
#[allow(clippy::large_enum_variant)]
#[repr(u8)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Pending<L: Layout = Small> {
    /// Priority, or nothing to ask.
    #[default]
    None,
    /// The coin flip's winner chooses who takes the first turn (see CR 103.1).
    PlayOrDraw { chooser: Seat },
    /// The London mulligan (see CR 103.5). Who is asked follows from the players' statuses.
    Mulligans,
    /// The active player discards down to their maximum hand size (see CR 514.1), carrying
    /// the number of cards already discarded in this cleanup step.
    Discard(u16),
    /// The legend rule (see CR 704.5j): `kept` holds the permanent each player chose to keep so
    /// far.
    LegendRule { kept: Bitboard<L::Slot> },
    /// A land being played asks whether its controller pays life so that it doesn't enter
    /// tapped ([`vellum_card::Rewrite::EntersTappedUnlessPayLife`]). `chosen` is the answer to
    /// [`Pending::EnterChoosing`], asked first where the land asks both: the page of the
    /// catalog, and the index of the option picked on it. `face` is the face the land is played
    /// with, as in every question a land being played asks.
    EnterPayingLife {
        slot: L::Slot,
        face: FaceIx,
        life: u8,
        chosen: Option<(u8, u8)>,
    },
    /// The active player declares attackers (see CR 508.1), one creature at a time: `attacker`
    /// is the creature just chosen, whose defender is still to choose, if any. `most` is the most
    /// the attack may cost, in mana and in permanents, [`u8::MAX`] for no limit: once the player has
    /// refused to pay for an attack with creatures that another player chose, the next attack
    /// proposed costs less (see CR 508.1h).
    ///
    /// Where teams share their turns, each active player declares attackers in seat order as a part of
    /// one declaration (see CR 805.10b). `done` holds those whose part is finished or who had no
    /// creature to attack with, and the next one declares. It is empty in every other game.
    DeclareAttackers {
        attacker: Option<L::Slot>,
        done: PlayerSet,
        most: u8,
    },
    /// A defending player declares blockers (see CR 509.1), one creature at a time: `blocker`
    /// is the creature just chosen, whose attacker is still to choose, if any. `done` holds the
    /// defending players already declared or passed over (see CR 802.4); the next one declares. A
    /// team that shares its turns pays for its blocks once all of it has declared (see CR 805.10d), so
    /// in the questions of that payment `done` holds those who have paid, and the teams before them.
    /// `most` is the most the blocks may cost, in mana and in life, [`u8::MAX`] for no limit: once the
    /// player has refused to pay the cost of blocks that another player chose for them, the
    /// next blocks proposed cost less (see CR 509.1d).
    DeclareBlockers {
        blocker: Option<L::Slot>,
        done: PlayerSet,
        most: u8,
    },
    /// The controller of `source` chooses which opposing creatures take lethal damage
    /// (see CR 510.1c and see CR 510.1d). `done` holds the sources already divided.
    CombatDamage {
        source: L::Slot,
        done: Bitboard<L::Slot>,
        lethal: L::Queue<LethalAssignment<L>, 32>,
    },
    /// A spell being cast or an ability being activated.
    Casting(Casting<L>),
    /// A body paused for an answer.
    Resolving(Resolving<L>),
    /// The turn-based actions of the step that has just begun, paused at a replacement
    /// effect's choice they asked (see [CR 616.1]): a dredge offered for the draw step's draw.
    /// They run again from the start with the answers recorded so far, as a paused
    /// resolution runs its body again.
    ///
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    StepActions(Resolving<L>),
    /// The return of the cards exiled until a permanent left the battlefield
    /// ([`crate::memos::ObjectMarks::RETURNING`]), paused at a choice one of them makes as it
    /// enters (see CR 614.12a): the permanent left where the engine had no run that could stop
    /// for the question, as when a state-based action destroys it.
    Returning(Resolving<L>),
    /// The controller of the face-down permanent in `slot` turns it face up, a special action
    /// (see CR 116.2b), and chooses which cost to pay or how to pay the chosen cost.
    // Leave the tag of the former post-resolution cast offer unassigned.
    TurningFaceUp {
        slot: L::Slot,
        cost: vellum_card::Cost,
        payment: FaceUpPayment<L>,
    } = 13,
    /// Permanents that entered the battlefield together, whose controllers choose the order
    /// of their timestamps (see [CR 613.7m]): "Objects controlled by the active player ... have an
    /// earlier relative timestamp in the order of that player's choice, followed by each
    /// other player in turn order." `group` holds those still to order, two or more of each
    /// player's; each pick gives the permanent picked the earliest of the timestamps left to
    /// its controller's.
    ///
    /// [CR 613.7m]: https://yawgatog.com/resources/magic-rules/#R6137m
    OrderEntered { group: Bitboard<L::Slot> },
    /// A land being played asks its controller for the value it chooses as it enters
    /// ([`vellum_card::Rewrite::Choose`]): playing a land is a special action, so nothing can
    /// pause in the middle of it to ask. A catalog longer than one decision holds is asked a
    /// page at a time, and `page` counts the pages the player has passed over with "another
    /// card". `pay_life` is the answer to [`Pending::EnterPayingLife`] of a land that also has a
    /// cost to enter; any other land that asks both asks for the value first. `copied` is the
    /// answer to [`Pending::EnterCopying`]: the value is one the copied card asks for.
    ///
    /// Once the value is chosen, or if the land asks for none, the same question asks about each
    /// additional counter it may enter with, as riot does: `counters` is then what it has
    /// answered so far.
    EnterChoosing {
        slot: L::Slot,
        face: FaceIx,
        page: u8,
        pay_life: bool,
        copied: Option<L::Slot>,
        counters: Option<EntryAnswers>,
    },
    /// The controller of the permanent in `slot` activates its mana ability `ability`, one
    /// activated only as an instant that makes one mana of any color, and chooses the color
    /// before it is activated.
    ManaColor {
        slot: L::Slot,
        ability: vellum_card::ObjectAbility,
    },
    /// The controller of the permanent in `slot` activates its outlet mana ability `ability`
    /// at priority: while `paid` holds fewer permanents than its cost takes
    /// ([`crate::table::outlet_takes`]), choosing the next one that pays it; then choosing which
    /// color of mana it adds.
    Outlet {
        slot: L::Slot,
        ability: vellum_card::ObjectAbility,
        paid: OutletPaid<L>,
    },
    /// Beginning the next turn, or the next step of this one where the current step is no cleanup
    /// step, paused to ask about replacing that event (see CR 614.10).
    TurnStart(Resolving<L>),
    /// Combat that has banding assigns exact amounts before damage is dealt.
    ExactCombatDamage(DamageDivision<L>),
    /// Before the opening hands are drawn, `chooser` may reveal a card from outside the game
    /// as their companion (see CR 103.2b). The players with a card they may reveal are asked
    /// in turn order from the starting player.
    Companion { chooser: Seat },
    /// Before the opening hands are drawn and after the companions are revealed, the owner of the
    /// commander in `slot` chooses its color (see CR 903.4b).
    CommanderColor { slot: L::Slot },
    /// `player` pays for the companion special action (see CR 116.2g): `remaining` is the
    /// mana still to pay, by a payment plan or under manual payment one source at a time.
    CompanionPayment { player: Seat, remaining: ManaCost },
    /// The cards of merged or melded permanents that went to their owners' graveyards or
    /// libraries, which each owner may arrange (see [CR 731.3a]): "If a merged permanent is
    /// put into its owner's graveyard or library, that player may arrange the new objects in
    /// any order." `group` holds those still to arrange, two or more of each owner's in each
    /// zone; each pick puts the card picked lowest of those left in its owner's zone.
    ///
    /// [CR 731.3a]: https://yawgatog.com/resources/magic-rules/#R7313a
    ArrangePiles { group: Bitboard<L::Slot> },
    /// A mana ability that is resolving asks which kind of mana to add.
    ManaType(ManaType<L>),
    /// The attackers are declared and tapped, and the active player pays `remaining`, what is
    /// left of the total cost to attack (see [CR 508.1h], see [CR 508.1i]), one plan or one
    /// source at a time. The attack is announced once it is all paid: this is the last step
    /// of declaring attackers. Where teams share their turns each active player pays for their own
    /// creatures, in seat order, and `done` holds those who paid before. It is empty in every other
    /// game.
    ///
    /// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
    /// [CR 508.1i]: https://yawgatog.com/resources/magic-rules/#R5081i
    PayingToAttack {
        remaining: ManaCost<L::Mana>,
        done: PlayerSet,
    },
    /// The attackers are declared and tapped, any mana they cost is paid, and the active player
    /// chooses the permanents that pay the rest of the cost to attack, those of
    /// [`vellum_card::Governed::AttackCostPart`] (see [CR 508.1h], see [CR 508.1j]), one at a
    /// time. `picked` holds those chosen so far. They stay where they are until the last is
    /// chosen, and then the whole cost is paid and the attack is announced. `done` holds the
    /// teammates who paid before, as in [`Pending::PayingToAttack`].
    ///
    /// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
    /// [CR 508.1j]: https://yawgatog.com/resources/magic-rules/#R5081j
    PayingPartsToAttack {
        picked: Bitboard<L::Slot>,
        done: PlayerSet,
    },
    /// The defending player declaring blockers has chosen them and paid any mana they cost, and
    /// chooses the permanents that pay the rest of the cost to block, those of
    /// [`vellum_card::Governed::AttackOrBlockCostPart`] (see [CR 509.1d], see [CR 509.1f]), one at a
    /// time. `picked` holds those chosen so far, as in [`Pending::PayingPartsToAttack`], and `done`
    /// the defending players who declared before them.
    ///
    /// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
    /// [CR 509.1f]: https://yawgatog.com/resources/magic-rules/#R5091f
    PayingPartsToBlock {
        picked: Bitboard<L::Slot>,
        done: PlayerSet,
    },
    /// The defending player declaring blockers has chosen them and pays `remaining`, what is left
    /// of the total cost to block (see [CR 509.1d], see [CR 509.1e]), one plan or one source at
    /// a time. `done` holds the defending players who declared before them, as in
    /// [`Pending::DeclareBlockers`]; the next one declares once it is all paid.
    ///
    /// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
    /// [CR 509.1e]: https://yawgatog.com/resources/magic-rules/#R5091e
    PayingToBlock {
        remaining: ManaCost<L::Mana>,
        done: PlayerSet,
    },
    /// The controller of the permanent in `slot` activates its mana-priced mana ability
    /// `ability` at priority and pays the remaining mana cost `remaining` of its price, by a
    /// payment plan or under manual payment one source at a time. `x` is the X announced for the
    /// ability, already counted in `remaining`, and 0 for a cost with no {X}.
    ManaPrice {
        slot: L::Slot,
        ability: vellum_card::ObjectAbility,
        remaining: ManaCost,
        x: u8,
    },
    /// A land being played that enters only if its controller pays a cost
    /// ([`vellum_card::Rewrite::EntersUnless`]) asks them to pay it: playing a land is a special
    /// action, so nothing can pause in the middle of it to ask. While `picked` is `None`, an
    /// optional cost asks whether they pay; then each answer picks one more object to pay
    /// with, `picked` holding those picked so far, until there are enough. `pay_life` is the
    /// answer to [`Pending::EnterPayingLife`], asked first where the land asks both. `copied` is
    /// the answer to [`Pending::EnterCopying`]: the cost is the copied card's.
    EnterPaying {
        slot: L::Slot,
        face: FaceIx,
        pay_life: bool,
        picked: Option<Bitboard<L::Slot>>,
        copied: Option<L::Slot>,
    },
    /// A land being played that may enter as a copy of a card
    /// ([`vellum_card::Rewrite::EnterAsCopy`]) asks its controller which, if any, before every
    /// other question of its entering: playing a land is a special action, so nothing can
    /// pause in the middle of it to ask. `pay_life` is the answer to
    /// [`Pending::EnterPayingLife`], as in [`Pending::EnterPaying`].
    EnterCopying {
        slot: L::Slot,
        face: FaceIx,
        pay_life: bool,
    },
    /// An explicit mana activation paused at a replacement choice.
    ManaAction(ManaAction<L>),
    /// State-based actions ask each owner of a commander put into a graveyard or exile whether
    /// to put it into the command zone (see CR 903.9a), one commander at a time
    /// ([`State::commanders_returning`]); `chosen` holds those whose owners said yes so far,
    /// which move together once all are asked.
    CommandZone { chosen: Bitboard<L::Slot> },
    /// The attackers are declared and tapped, and the active player chooses whether to exert
    /// the attacker in `attacker` (see CR 701.43d and see CR 508.1g), an optional cost to
    /// attack paid as it attacks. The attackers with an exert ability are asked one at a time
    /// in battlefield order; then any cost to attack is paid and the attack is announced.
    Exert { attacker: L::Slot },
    /// The untap step's question to the active player (see CR 502.3): which of their tapped
    /// permanents with "You may choose not to untap this artifact during your untap step"
    /// stay tapped. `kept` holds those chosen so far; once they are done, the rest untap
    /// together. `types` are the card types they chose for this step ([`Pending::UntapOfType`]).
    ///
    /// Where teams share their turns, the active players are asked one after the other before
    /// anything untaps. `teammate` is the one asked if it isn't [`crate::state::Turn::active`], here
    /// and in the step's two other questions, and `kept` holds what the players before them keep tapped too.
    KeepTapped {
        kept: Bitboard<L::Slot>,
        types: vellum_card::Types,
        teammate: Option<Seat>,
    },
    /// The untap step's first question to the active player (see CR 502.3): which card type they
    /// untap, asked once for each permanent that has them choose one ("each player chooses
    /// artifact, creature, or land during their untap step"). `asked` holds the permanents whose
    /// questions are answered, `times` how many answers the one asking now has, of a stack of
    /// identical tokens, and `types` the types named: a permanent untaps only if it has all of
    /// them. `kept` and `teammate` are as in [`Pending::KeepTapped`].
    UntapOfType {
        asked: Bitboard<L::Slot>,
        times: u8,
        types: vellum_card::Types,
        kept: Bitboard<L::Slot>,
        teammate: Option<Seat>,
    },
    /// The untap step's other question to the active player (see CR 502.3): which of the
    /// permanents that a rule lets them untap only some of ("Players can't untap more than one
    /// nonbasic land during their untap steps") untap. `kept` holds those that stay tapped by an
    /// answer so far, and `picked` those chosen to untap under the limit asked about. `teammate` is
    /// as in [`Pending::KeepTapped`].
    LimitUntap {
        kept: Bitboard<L::Slot>,
        picked: Bitboard<L::Slot>,
        teammate: Option<Seat>,
    },
    /// State-based actions would destroy a permanent for its damage, several effects would
    /// replace that (umbra armor of several Auras, or of one beside a regeneration shield), and
    /// its controller chooses which one applies (see CR 616.1), one permanent at a time. The
    /// destructions happen together once all are answered. `chosen` holds each answer: the
    /// permanent, and then the effect that saves it. Both, because one effect may save several permanents
    /// ([`vellum_card::Replaced::DestroyedMatching`]).
    ReplaceDestruction {
        chosen: L::Queue<(L::Slot, SavedBy<L>), 8>,
    },
    /// Whether to tap an eligible creature for an attacker's enlist cost (see [CR 702.154a]):
    /// each enlist ability of each declared attacker is asked in battlefield order, after
    /// exert, when at least one eligible creature can be tapped. `seen` is how many enlist
    /// abilities on `attacker` have already been asked.
    ///
    /// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
    Enlist { attacker: L::Slot, seen: u8 },
    /// The controller of `battle`, which has no player who can protect it designated, chooses
    /// its new protector among several (see CR 704.5x and 704.5y).
    ChooseProtector { battle: L::Slot },
    /// The controller of `creature`, which has no sector designation while space sculptor is in
    /// the game, chooses its sector (see CR 704.5u).
    ChooseSector { creature: L::Slot },
    /// `player` pays the unlock cost of the locked door `door` of the Room in `slot`, a special
    /// action (see CR 116.2m): `remaining` is the mana still to pay, by a payment plan or under
    /// manual payment one source at a time.
    UnlockingDoor {
        player: Seat,
        slot: L::Slot,
        door: vellum_card::Door,
        remaining: ManaCost,
    },
    /// The player who pays the mana of something other than a spell, an activation on the stack
    /// or a cost asked by a resolving effect chooses how many symbols of a color to pay with
    /// 2 life each ([`vellum_card::Governed::LifeForMana`]), before paying the rest.
    ColorForLife(ColorForLife<L>),
    /// `player` plots the card in `slot`, on top of their library, for its mana cost, a special
    /// action (see CR 116.2k): `remaining` is the mana still to pay, by a payment plan or under
    /// manual payment one source at a time. While it has Phyrexian symbols, the question is how
    /// many of them are paid with life (see CR 107.4f).
    PlottingTop {
        player: Seat,
        slot: L::Slot,
        remaining: ManaCost,
    },
    /// Whether the defending player pays the total cost of the blocks that another player chose
    /// for them (see [CR 509.1d]). Refusing takes the blocks back, and others are proposed. `done`
    /// holds the defending players who declared before them, as in [`Pending::DeclareBlockers`].
    ///
    /// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
    AgreeToBlock { done: PlayerSet },
    /// Whether the active player pays the total cost of an attack with creatures that another player
    /// chose for them (see [CR 508.1h]). None of them has tapped yet. Refusing takes the attackers
    /// back, and others are proposed. `done` holds the teammates whose part of the attack is finished,
    /// as in [`Pending::DeclareAttackers`].
    ///
    /// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
    AgreeToAttack { done: PlayerSet },
    /// A state-based loss replacement can ask which source or life replacement
    /// to apply, a permanent put into a graveyard which replacement applies to it, and an Aura
    /// that day or night turns over during the check which player it is attached to. Replay the
    /// check from before any of its simultaneous actions.
    ReplacingLoss(Resolving<L>),
    /// `player` pays to stop the delayed triggered ability at place `delayed` of
    /// [`State::delayed`] from triggering (see CR 116.2c): `remaining` is the mana still to pay, as
    /// for [`Pending::CompanionPayment`].
    CancelDelayedPayment {
        player: Seat,
        delayed: L::Index,
        remaining: ManaCost,
    },
    /// `player` pays to end the continuous effect whose mark is at place `effect` of
    /// [`State::effects`] ([`State::ended_for`], see CR 116.2c): `remaining` is the mana still to
    /// pay, as for [`Pending::CompanionPayment`].
    EndEffectPayment {
        player: Seat,
        effect: L::Index,
        remaining: ManaCost,
    },
    /// Before the opening hands are drawn and after the commanders' colors are chosen, `player` may
    /// reveal a `card` from their deck and exile cards they drafted ([`BeforeShuffle`]).
    ExileBeforeShuffle {
        player: Seat,
        card: L::Card,
        asks: BeforeShuffle,
    },
    /// The land in `slot` moving onto the battlefield as it is played with `face`, paused at a
    /// choice it makes as it enters. A land that an effect has enter as a copy asks these as
    /// the move does, since they are the copied card's and which card that is may depend on an
    /// order its controller chooses (see CR 616.1c). `pay_life` is what they agreed to before.
    PlayingLand {
        paused: Resolving<L>,
        slot: L::Slot,
        face: FaceIx,
        pay_life: bool,
    },
    /// The legend rule putting the unkept legendary permanents into their owners' graveyards
    /// ([`Pending::LegendRule`]), paused at a replacement choice for one of those moves
    /// (see CR 616.1). `kept` is the legendary permanents their controllers chose to keep.
    ApplyingLegendRule {
        paused: Resolving<L>,
        kept: Bitboard<L::Slot>,
    },
    /// Which permission `player` plays the card in `slot`, still in a graveyard or on top of a library,
    /// under, where several that differ let them (see CR 601.3). It is asked before the card moves,
    /// since a permission may be for only some cards of the zone. `costs` are those the spell of its face `face` is
    /// cast for, or `None` for a land.
    PlayingUnder {
        player: Seat,
        slot: L::Slot,
        face: FaceIx,
        costs: Option<vellum_card::Castings>,
    },
}

impl Copy for Pending<Small> {}

/// A run outside a resolution that can pause at a question and run again from its start
/// ([`State::pause_run`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PausedRun<S: crate::SlotId = crate::Slot> {
    /// [`Pending::StepActions`].
    StepActions,
    /// [`Pending::TurnStart`].
    TurnStart,
    /// [`Pending::Returning`].
    Returning,
    /// [`Pending::ReplacingLoss`].
    ReplacingLoss,
    /// [`Pending::PlayingLand`].
    PlayingLand {
        slot: S,
        face: FaceIx,
        pay_life: bool,
    },
    /// [`Pending::ApplyingLegendRule`].
    LegendRule { kept: Bitboard<S> },
}

impl<L: Layout> Pending<L> {
    /// The paused run the question belongs to: a resolution, a step's turn-based actions, the
    /// start of a turn or the return of exiled cards, each run again from its start with the answers it records.
    pub fn paused(&self) -> Option<&Resolving<L>> {
        match self {
            Pending::Resolving(r)
            | Pending::StepActions(r)
            | Pending::TurnStart(r)
            | Pending::ReplacingLoss(r)
            | Pending::Returning(r)
            | Pending::PlayingLand { paused: r, .. }
            | Pending::ApplyingLegendRule { paused: r, .. } => Some(r),
            Pending::None
            | Pending::PlayOrDraw { .. }
            | Pending::Mulligans
            | Pending::Discard(_)
            | Pending::LegendRule { .. }
            | Pending::EnterPayingLife { .. }
            | Pending::DeclareAttackers { .. }
            | Pending::DeclareBlockers { .. }
            | Pending::CombatDamage { .. }
            | Pending::ExactCombatDamage(_)
            | Pending::Casting(_)
            | Pending::TurningFaceUp { .. }
            | Pending::OrderEntered { .. }
            | Pending::EnterChoosing { .. }
            | Pending::EnterPaying { .. }
            | Pending::EnterCopying { .. }
            | Pending::ManaAction(_)
            | Pending::ManaColor { .. }
            | Pending::Outlet { .. }
            | Pending::ManaType(_)
            | Pending::ManaPrice { .. }
            | Pending::Companion { .. }
            | Pending::CommanderColor { .. }
            | Pending::ExileBeforeShuffle { .. }
            | Pending::CompanionPayment { .. }
            | Pending::CancelDelayedPayment { .. }
            | Pending::EndEffectPayment { .. }
            | Pending::UnlockingDoor { .. }
            | Pending::ColorForLife(_)
            | Pending::PlottingTop { .. }
            | Pending::PlayingUnder { .. }
            | Pending::PayingToAttack { .. }
            | Pending::PayingPartsToAttack { .. }
            | Pending::PayingPartsToBlock { .. }
            | Pending::PayingToBlock { .. }
            | Pending::AgreeToBlock { .. }
            | Pending::AgreeToAttack { .. }
            | Pending::ArrangePiles { .. }
            | Pending::CommandZone { .. }
            | Pending::Exert { .. }
            | Pending::Enlist { .. }
            | Pending::KeepTapped { .. }
            | Pending::LimitUntap { .. }
            | Pending::UntapOfType { .. }
            | Pending::ReplaceDestruction { .. }
            | Pending::ChooseSector { .. }
            | Pending::ChooseProtector { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests;
