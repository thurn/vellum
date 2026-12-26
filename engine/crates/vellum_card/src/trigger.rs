//! Triggers: what a triggered ability triggers on, said as an event, the object it is about
//! and the player it happens to or who does it.

use crate::continuous::{Draws, Duration};
use crate::counter::CounterKind;
use crate::effect::{Condition, Players};
use crate::filter::Filter;
use crate::ids::{TurnStep, Zone, ZoneSet};

mod acts;
mod attackers;
mod cast_number;
mod constructors;
mod counters;
mod damage;
mod doors;
mod double_faced;
mod event;
mod identity;
mod mana;
mod named;
mod room;
mod subject;

pub use acts::{Act, Acts};
pub use attackers::Declared;
pub use cast_number::CastNumber;
pub use damage::{DamageTaker, Dealing, DealtTo};
pub use event::Cause;
pub use room::Room;
pub use subject::Subject;

/// What a triggered ability triggers on
/// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)): "Whenever a game event
/// or game state matches a triggered ability's trigger event, that ability automatically
/// triggers."
///
/// A product, so that a card says a new trigger with entries that exist: "whenever an
/// opponent casts a noncreature spell" is [`TriggerEvent::Casts`], a filter and
/// [`Players::EachOpponent`], not an entry of its own. The engine matches a trigger by its
/// event's kind, and a game's card table refuses a product no code of the engine matches
/// (`vellum_kernel`'s `TableError::Trigger`), so a definition that compiles and builds a
/// table triggers as it reads.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "batching and delayed timing describe separate properties"
)]
pub struct Trigger {
    /// What happens.
    pub event: TriggerEvent,
    /// An alternative event for the same ability, with its own subject and player.
    pub alternative: Option<&'static Trigger>,
    /// Which object it happens to or which does it, for an event that has one.
    pub subject: Subject,
    /// Which player it happens to or who does it, for an event that has one: any of these
    /// players, read for the ability's controller. [`Players::EachPlayer`] is "a player",
    /// whoever it is, and what a trigger says of an event that has no player.
    pub whose: Players,
    /// Whether one simultaneous zone change counts as a single occurrence for this ability.
    pub batched: bool,
    /// Whether this is a delayed triggered ability, which an effect makes and no object has
    /// printed ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)): "An effect
    /// may create a delayed triggered ability that can do something at a later time." It is
    /// said like any other, with the word "next", and triggers once
    /// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)): "A delayed
    /// triggered ability will trigger only once--the next time its trigger event
    /// occurs--unless it has a stated duration".
    pub delayed: bool,
    /// Whether a delayed step trigger waits for the next turn's occurrence of that step, or
    /// for [`Players::You`], for that step of its controller's next turn: the first turn of
    /// theirs to begin after the one in which the ability was created
    /// ([`Trigger::your_next_turn_step`]).
    pub next_turn: bool,
    /// Whether this delayed ability can trigger only in the extra turn an effect schedules.
    pub exact_turn: bool,
    /// Whether a one-shot delayed trigger expires with the turn that created it.
    pub this_turn: bool,
    /// Whether it waits for the step of the phase just added ([`Trigger::beginning_of_that_combat`]).
    pub that_phase: bool,
    /// The ordinal and scope of a cast event, if this trigger counts spells this turn.
    pub cast_number: Option<CastNumber>,
    /// How long a delayed triggered ability with a stated duration lasts ([`Trigger::until`]):
    /// it triggers every time its event happens until then, not once
    /// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)).
    pub until: Option<Duration>,
    /// Whether this delayed trigger happens only to an object with the card name that the
    /// resolution making it chose ([`Trigger::with_the_chosen_name`]).
    pub chosen_name: bool,
    /// Whether this delayed trigger happens only to a spell of the creature type that the
    /// resolution making it chose ([`Trigger::of_the_chosen_type`]).
    pub chosen_type: bool,
    /// "Whenever you and/or at least one permanent you control becomes the target": the
    /// controller of the ability counts beside the permanents the subject accepts, and one
    /// spell or ability that targets any of them, however many, triggers it once
    /// ([`Trigger::or_you`]). Leyline of Combustion.
    pub or_you: bool,
}

/// The event of a trigger: one of the kinds of event the engine raises. An entry names what
/// happens and never which object or player it happens to ([`Subject`], [`Players`]).
///
/// Two events are the same when they are the same entry, and for [`TriggerEvent::State`] the
/// same condition: the same static, compared by address, since a [`Condition`] has no
/// equality of its own.
#[derive(Clone, Copy, Debug)]
pub enum TriggerEvent {
    /// "When [subject] enters"
    /// ([CR 603.6a](https://yawgatog.com/resources/magic-rules/#R6036a)).
    Enters,
    /// A permanent entered the battlefield directly from the specified zone.
    EntersFrom(Zone),
    /// A permanent entered the battlefield from this zone, or was cast from it as a spell and
    /// entered from the stack. Batched ([`Trigger::batched`]), it is "Whenever one or more nontoken
    /// creatures enter, if one or more of them entered from exile or was cast from exile": one
    /// such permanent is enough, and a group with none never makes the ability trigger, so it
    /// doesn't use up "This ability triggers only once each turn." The "if" is part of the event
    /// because nothing later changes where a permanent came from ([CR 603.4]): "If the ability
    /// triggers, it checks the stated condition again as it resolves." Extraordinary Journey.
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    EntersFromOrCastFrom(Zone),
    /// "Whenever [whose] play [subject]", a land: a player plays a land
    /// ([CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051)): "Playing a land is a
    /// special action ... the player simply puts the land onto the battlefield." Only a land
    /// played: one an effect puts onto the battlefield was not played
    /// ([CR 305.4](https://yawgatog.com/resources/magic-rules/#R3054)): "Effects may also allow
    /// players to “put” lands onto the battlefield. This isn't the same as “playing a land”".
    /// The player is the one who played it, who controls it as it enters. City of Traitors'
    /// "When you play another land", Burgeoning's "Whenever an opponent plays a land" and Horn
    /// of Greed's "Whenever a player plays a land" say it.
    PlaysLand,
    /// "When [subject] enters untapped": it enters, and is untapped as it does. A permanent
    /// that enters tapped never triggers it, even if it untaps before the ability would
    /// trigger: an ability triggers as its event happens
    /// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)): "Whenever a game
    /// event or game state matches a triggered ability's trigger event, that ability
    /// automatically triggers."
    EntersUntapped,
    /// "Whenever [subject] enters attacking" ([`Trigger::enters_attacking`]): a permanent is put
    /// onto the battlefield attacking. It was never declared as an attacker, so "whenever
    /// [subject] attacks" does not trigger on it ([CR 508.4]): "Such creatures are "attacking"
    /// but, for the purposes of trigger events and effects, they never "attacked."" One that an
    /// effect would have enter attacking but that attacks nothing (see CR 508.4a) enters without
    /// attacking. The object is the permanent. Arni Metalbrow's.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    EntersAttacking,
    /// "When [subject] dies": a leaves-the-battlefield ability, which looks back in time
    /// ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)).
    Dies,
    /// "When [subject] leaves the battlefield", for any zone: a leaves-the-battlefield
    /// ability, which looks back in time (CR 603.10a).
    Leaves,
    /// "Whenever [subject] attacks"
    /// ([CR 508.3a](https://yawgatog.com/resources/magic-rules/#R5083a)): it "triggers if
    /// that creature is declared as an attacker." Once for each such creature.
    Attacks,
    /// "Whenever [subject] attacks a battle" ([CR 508.3a]): it "triggers if that creature is
    /// declared as an attacker attacking that player or permanent." Any battle counts, whoever
    /// controls or protects it. The object and the player are those of
    /// [`TriggerEvent::Attacks`], the player being the battle's protector.
    ///
    /// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
    AttacksBattle,
    /// "Whenever [whose] attack": once for a declaration of attackers
    /// ([CR 508.3d](https://yawgatog.com/resources/magic-rules/#R5083d)): it "triggers if
    /// one or more creatures that player controls are declared as attackers." The subject is
    /// the attackers it counts: "whenever you attack with one or more [subject]", and the
    /// [`Declared`] how many of them the declaration must have, as Armasaur Guide's "Whenever
    /// you attack with three or more creatures" says ([`Trigger::attack_with`]). The amount is
    /// the number of the subject's creatures declared.
    PlayerAttacks(Declared),
    /// "[Subject] attacking causes a triggered ability of that creature to trigger."
    /// With [`Cause::Entering`], "a permanent entering causes a triggered ability to trigger",
    /// whatever object has the ability, and the subject is any
    /// ([`Trigger::ENTERING_CAUSES_A_TRIGGER`]). The event names the ability on the stack
    /// (CR 603.3b).
    AbilityTriggers { cause: Cause },
    /// "At the beginning of [whose] [step]"
    /// ([CR 500.6](https://yawgatog.com/resources/magic-rules/#R5006)): "When a phase or
    /// step begins, any abilities that trigger 'at the beginning of' that phase or step
    /// trigger." The player is the one whose turn it is. No subject.
    Step(TurnStep),
    /// "At the beginning of [whose] main phase": either of a turn's two
    /// ([CR 505.1](https://yawgatog.com/resources/magic-rules/#R5051)): "There are two main
    /// phases in a turn." The first alone is [`TurnStep::PrecombatMain`]. No subject.
    MainPhase,
    /// "Whenever [whose] create one or more [subject] tokens": once for all of one event's.
    CreatesTokens,
    /// "Whenever [whose] create a [subject] token": once for each such token (CR 603.2c).
    CreatesTokenEach,
    /// "Whenever [whose] cast [subject]", a spell.
    Casts,
    /// "Whenever [whose] discard [subject]", a card: once for each card discarded
    /// ([CR 603.2c](https://yawgatog.com/resources/magic-rules/#R6032c)): "An ability triggers
    /// only once each time its trigger event occurs. However, it can trigger repeatedly if one
    /// event contains multiple occurrences." The discarding player is the card's owner
    /// ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)): "To discard a card,
    /// move it from its owner's hand to that player's graveyard." [`Trigger::batched`], it is
    /// "discard one or more [subject]", once for all the cards discarded together, and its amount
    /// is how many of them the subject accepts.
    Discards,
    /// "Whenever [whose] draw a card": once for each card drawn (CR 603.2c), each draw one
    /// event of its own ([CR 121.2](https://yawgatog.com/resources/magic-rules/#R1212)): "If a
    /// player is instructed to draw multiple cards, that player performs that many individual
    /// card draws." A draw that a replacement effect replaced never happens
    /// ([CR 614.6](https://yawgatog.com/resources/magic-rules/#R6146)), so it triggers nothing.
    /// No subject. The trigger may exclude the first card drawn in each draw step.
    Draws(Draws),
    /// "Whenever [subject] becomes the target of a spell or ability" ([CR 603.2e]): "Some
    /// trigger events use the word 'becomes' ... These trigger only at the time the named
    /// event happens". It happens as a spell or ability is put on the stack with the object
    /// among its targets: a spell's targets are chosen as it is cast ([CR 115.1a]), an
    /// activated ability's as it is activated, and a triggered ability's as it is put on the
    /// stack. Once for each spell or ability, however many of its targets the object is. The
    /// player is the spell's or ability's controller.
    ///
    /// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
    /// [CR 115.1a]: https://yawgatog.com/resources/magic-rules/#R1151a
    BecomesTarget,
    /// "Whenever [subject] mutates" ([CR 702.140d]): "An ability that triggers whenever a
    /// creature mutates triggers when a spell merges with a creature as a result of a
    /// resolving mutating creature spell." Every such ability of the merged permanent sees
    /// it, from its top card or from a card under it. The player is the spell's controller.
    ///
    /// [CR 702.140d]: https://yawgatog.com/resources/magic-rules/#R702140d
    Mutates,
    /// "When [condition]": a state trigger ([CR 603.8]): "Some triggered abilities trigger when
    /// a game state (such as a player controlling no permanents of a particular card type) is
    /// true, rather than triggering when an event occurs. These abilities trigger as soon as the
    /// game state matches the condition." The condition is read for the ability's controller and
    /// object, as an intervening "if" is, and only as it triggers: "A state-triggered ability
    /// doesn't trigger again until the ability has resolved, has been countered, or has
    /// otherwise left the stack." No subject.
    ///
    /// [CR 603.8]: https://yawgatog.com/resources/magic-rules/#R6038
    State(&'static Condition),
    /// "Whenever [subject] deals [dealing] damage [to]": a source dealing damage
    /// ([CR 120.1]): "An object that deals damage is the source of that damage." `dealing` says
    /// whether combat damage, noncombat damage or either counts, and `to` whom it is dealt
    /// ([`DealtTo`]), which also says what the trigger's object and player are. Damage that was
    /// prevented was never dealt ([CR 603.2g]): "An event that's prevented or replaced won't
    /// trigger anything." Each recipient of each event of damage is an occurrence, so a creature
    /// blocked by two creatures that deals combat damage to both triggers "deals combat damage
    /// to a creature" twice, and one with double strike triggers in both combat damage steps.
    /// Hypnotic Specter, Abyssal Specter, Stigma Lasher, Voracious Cobra and Kashi-Tribe
    /// Warriors.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    /// [CR 603.2g]: https://yawgatog.com/resources/magic-rules/#R6032g
    ///
    /// With `at_least`, "deals N or more damage" (Spinneret and Spiderling's "deals 4 or more
    /// damage"): it counts all the damage the source deals at one time, to every recipient
    /// ([CR 510.2]): "all combat damage that's been assigned is dealt simultaneously." So it
    /// triggers once for a combat damage step or an instruction, with the total. Its `to` is
    /// [`DealtTo::Anything`], and `check` refuses any other.
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    ///
    /// With `exactly_toughness`, "deals noncombat damage to a creature equal to that creature's
    /// toughness" ([`Trigger::deals_damage_equal_to_toughness`]).
    DealsDamage {
        dealing: Dealing,
        to: DealtTo,
        at_least: Option<u8>,
        exactly_toughness: bool,
    },
    /// When a face-down permanent turns face up (see CR 708.8).
    TurnedFaceUp,
    /// "When [subject] becomes monstrous" ([CR 701.37a]): the monstrosity action made it
    /// monstrous. One that was monstrous already does not become so again.
    ///
    /// [CR 701.37a]: https://yawgatog.com/resources/magic-rules/#R70137a
    BecomesMonstrous,
    /// "When this card becomes plotted" ([CR 702.170c]): "In addition to the plot special action,
    /// some spells and abilities cause a card in exile to become plotted." It triggers from exile
    /// however the card became plotted, so its ability says `.in_zones(ZoneSet::EXILE)`.
    ///
    /// [CR 702.170c]: https://yawgatog.com/resources/magic-rules/#R702170c
    BecomesPlotted,
    /// A single chapter threshold or a consecutive range of thresholds for the same effect.
    /// Each threshold crossed upward by putting lore counters on the source triggers separately.
    Chapter { first: u8, last: u8 },
    /// "Whenever the final chapter ability of a Saga [whose] control resolves" (CR 715.2d).
    FinalSagaChapterResolves,
    /// "Whenever [subject] becomes the target of a spell." Like `BecomesTarget`, but the
    /// object the trigger records is the targeting spell and the player is its controller.
    BecomesTargetOfSpell,
    /// [`TriggerEvent::BecomesTargetOfSpell`] whose object is the permanent targeted ("it").
    BecomesTargetOfSpellPermanent,
    /// [`TriggerEvent::BecomesTargetOfSpell`] of a spell the filter accepts: "an Aura spell".
    BecomesTargetOfSpellOf(&'static Filter),
    /// "Whenever [subject] becomes the target of an ability of a [filter]": an ability, never
    /// a spell, whose source the filter accepts. Skophos Maze-Warden's "an ability of a land
    /// you control named Labyrinth of Skophos". The player is the ability's controller.
    BecomesTargetOfAbilityOf(&'static Filter),
    /// "Whenever you become the target of a spell or ability [whose] controls" ([CR 115.1]), once for
    /// each. No subject. It records what [`TriggerEvent::BecomesTargetOfSpellOrAbility`] does, and
    /// [`Trigger::also`] joins that to it for "you or another permanent you control".
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    YouBecomeTargetOfSpellOrAbility,
    /// "Whenever [subject] phases in", once for each permanent (see CR 702.26c), which its
    /// controller's untap step does. The object is the permanent. King of the Oathbreakers.
    PhasesIn,
    /// "At the beginning of [whose] first [step] each turn" (see [CR 500.6]).
    ///
    /// [CR 500.6]: https://yawgatog.com/resources/magic-rules/#R5006
    FirstStep(TurnStep),
    /// A permanent becomes a particular Class level (see CR 717.2a).
    ClassLevel(u8),
    /// "Whenever [whose] cast [subject] from [zone]", the zone it occupied before casting.
    CastsFrom(Zone),
    /// "Whenever [whose] play a land from [zones] or cast a spell from [zones]", or without
    /// `lands` "whenever [whose] cast a spell from [zones]" ([CR 701.18b]): "To play a card
    /// means to play that card as a land or to cast that card as a spell, whichever is
    /// appropriate." The zone is the one the card was in before it was played. The trigger's
    /// object is the land or the spell, and its player the one who played it. A copy put on
    /// the stack is not cast, so it triggers nothing (see CR 707.10). [`ZoneSet::OUTSIDE_HAND`]
    /// says "from anywhere other than your hand". Ghost-Spider, Shadow of the Goblin and
    /// Spider-Verse.
    ///
    /// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
    PlaysFrom { from: ZoneSet, lands: bool },
    /// The event of a reflexive triggered ability, which no game event matches: an
    /// [`crate::Effect::Reflexive`] of its face makes it trigger as that instruction is
    /// carried out ([CR 603.12]): "These reflexive triggered abilities follow the rules for
    /// delayed triggered abilities (see rule 603.7), except that they're checked immediately
    /// after being created and trigger based on whether the trigger event or events occurred
    /// earlier during the resolution of the spell or ability that created them." Written only
    /// as [`Trigger::REFLEXIVE`], which is delayed, so no object has it printed.
    ///
    /// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
    Reflexive,
    /// "When an exiled card enters under [whose] control this way", a delayed trigger that no
    /// object listens for ([`Trigger::returned_by_this`]). The object is the permanent.
    ReturnedByThis,
    /// "Whenever [subject] blocks" when `what` is `None`: once for each creature declared as a
    /// blocker, even if it blocks several attackers (see CR 509.3a). The object is the blocker.
    /// With a filter, "blocks a [filter] creature": once for each attacking creature the filter
    /// accepts ([CR 509.3b]): "An ability that reads “Whenever [a creature] blocks a creature,
    /// . . .” triggers once for each attacking creature the creature with the ability blocks."
    /// The attacker is read as blockers are declared, so one that gains or loses flying later
    /// changes nothing. That attacker is the trigger's object ("that creature"), and the player
    /// its controller. Skystinger's "blocks a creature with flying".
    ///
    /// [CR 509.3b]: https://yawgatog.com/resources/magic-rules/#R5093b
    Blocks { what: Option<&'static Filter> },
    /// "Whenever [whose] become the monarch", "whenever [whose] take the initiative": each
    /// time a player takes the designation, even one who already held it (see CR 727.5).
    /// No subject. The player is the one who takes it.
    Takes(crate::PlayerDesignation),
    /// "Whenever one or more [subject] deal combat damage to [whose]": once for the creatures
    /// of one controller that dealt combat damage to one player at the same time, however
    /// many (see [CR 510.2]): "all combat damage that's been assigned is dealt
    /// simultaneously." The player is the controller of those creatures, and the amount the
    /// damage they dealt in all. [`Objects::Carried`] is those creatures.
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    CombatDamageBatch,
    /// "Whenever one or more [subject] deal combat damage to a player or battle":
    /// [`TriggerEvent::CombatDamageBatch`], and once too for the creatures of one controller that
    /// dealt combat damage to one battle at the same time, whoever protects it. For a battle the
    /// player is its protector.
    CombatDamageBatchOrBattle,
    /// "When you reveal this card this way", the triggered ability miracle's static ability is
    /// linked to ([CR 702.94a]): "You may reveal this card from your hand as you draw it if
    /// it's the first card you've drawn this turn. When you reveal this card this way, you may
    /// cast it by paying [cost] rather than its mana cost." Written only as
    /// [`Trigger::MIRACLE`] on an ability that works from the hand: the draw that reveals the
    /// card makes it trigger, so no object listens for it.
    ///
    /// [CR 702.94a]: https://yawgatog.com/resources/magic-rules/#R70294a
    Miracle,
    /// "When you move your venture marker into this room", the trigger of the ability of the
    /// room it holds ([`crate::Ability::room`], see CR 309.4c). Venturing moves the marker and
    /// makes the room's ability trigger, so no object listens for it.
    Room(&'static Room),
    /// "When [subject] is put into [whose] graveyard from [zone]", or "from anywhere" when
    /// the zone is `None`. From the battlefield alone it looks back (see CR 603.10a).
    /// Otherwise it matches after the move, as most triggers do ([CR 603.10]):
    /// "Normally, objects that exist immediately after an event are checked to see if the
    /// event matched any trigger conditions". The player is the graveyard's owner. A card
    /// discarded into a graveyard is put into it too. Only a card matches after the move.
    ///
    /// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
    PutIntoGraveyard { from: Option<Zone> },
    /// "Whenever [subject] is put into a graveyard from [zones]": as for
    /// [`TriggerEvent::PutIntoGraveyard`] (CR 603.10), with a set of origin zones.
    PutIntoGraveyardFrom(ZoneSet),
    /// "Whenever [subject] leaves [whose] graveyard", a card, for any zone: it looks back in
    /// time ([CR 603.10a]): "Some zone-change triggers look back in time. These are ...
    /// abilities that trigger when a card leaves a graveyard". So it is matched before the card
    /// moves, against the card as it is in the graveyard. The player is the graveyard's owner.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    LeavesGraveyard,
    /// "Whenever one or more [subject] are put into exile from [zones]", cards that move there
    /// together from any of the zones. The player is the owner of the library or graveyard: "from
    /// your library and/or your graveyard", whoever exiles them. It looks back in time
    /// ([CR 603.10a]): "Some zone-change triggers look back in time. These are
    /// leaves-the-battlefield abilities, ... abilities that trigger when a card leaves a
    /// graveyard", so it is matched before they move, and a permanent exiled among them sees
    /// the others. The rule names no cards leaving a library, which are matched with the rest
    /// because one event may take cards from both. A token is no card ([CR 111.6]), so exiling only tokens triggers nothing.
    /// `check` accepts it only batched and from a library, a graveyard or the battlefield, or from
    /// every zone at once ([`ZoneSet::NOT_EXILE`]), and for one player only without the battlefield. Ketramose, the New Dawn's, and Laelia, the
    /// Blade Reforged's.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    PutIntoExile { from: ZoneSet },
    /// "Whenever one or more [permanents] and/or [cards in a graveyard] are put into exile": as
    /// [`TriggerEvent::PutIntoExile`], but a token among them triggers it too, since a creature is
    /// a creature whether or not a card represents it ([CR 111.1]): "Some effects put tokens onto
    /// the battlefield. A token is a marker used to represent any permanent that isn't
    /// represented by a card." Kaya, Spirits' Justice.
    ///
    /// The effect of either event can name the cards of that batch, in exile, as
    /// [`Objects::Carried`], and no token is among those.
    ///
    /// [CR 111.1]: https://yawgatog.com/resources/magic-rules/#R1111
    PermanentOrCardPutIntoExile { from: ZoneSet },
    /// "When [subject] dies or is put into exile": it goes from the battlefield to a graveyard
    /// or to exile, and to no other zone. It is a leaves-the-battlefield ability, which looks
    /// back in time ([CR 603.10a]): "Some zone-change triggers look back in time. These are
    /// leaves-the-battlefield abilities". The object is the permanent and the player its
    /// controller, as [`TriggerEvent::Leaves`] has them. Syr Vondam, Sunstar Exemplar's. A
    /// delayed ability with it waits for the object it carries, as earthbend's does (see
    /// CR 701.66a).
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    DiesOrExiled,
    /// A permanent leaves the battlefield for any zone but a graveyard: "leaves the battlefield
    /// without dying". [CR 700.4]: "The term dies means “is put into a graveyard from the
    /// battlefield.”" It looks back in time (see [CR 603.10a]). It may be batched.
    ///
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    LeavesWithoutDying,
    /// "When [subject] is returned to hand": a permanent, token or card, goes from the battlefield
    /// to its owner's hand, whoever's hand that is and for whatever reason, a cost among them. A
    /// card that goes to a hand from another zone is no permanent. It looks back in time (see
    /// [CR 603.10a]), and may be batched: "whenever one or more noncreature permanents are
    /// returned to hand". The object is the permanent and the player its controller, as
    /// [`TriggerEvent::Leaves`] has them. Tameshi, Reality Architect.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    ReturnedToHand,
    /// "When [subject] is exiled from the battlefield while you're activating a craft ability":
    /// as one of its materials, as the permanent with the ability, or by a mana ability its
    /// player activates to pay for it. It looks back in time (see [CR 603.10a]), and goes on the
    /// stack above the craft ability, the next time a player would receive priority (see
    /// [CR 603.3]). A card exiled from a graveyard does not trigger it. Market Gnome.
    ///
    /// [CR 603.3]: https://yawgatog.com/resources/magic-rules/#R6033
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    ExiledToCraft,
    /// "Whenever [subject] becomes blocked", an attacking creature, when `by` is `None`: once
    /// however many creatures block it ([CR 509.3c]): such an ability "generally triggers only
    /// once each combat for that creature, even if it's blocked by multiple creatures". With a
    /// filter, "becomes blocked by a [filter] creature": once for each blocking creature the
    /// filter accepts ([CR 509.3d]): such an ability "triggers once for each creature that
    /// blocks the specified creature." That blocker is the
    /// trigger's object, which effects name as [`crate::Objects::TriggeredOn`] ("that
    /// creature"); with no filter the object is the attacker. Both trigger only as blockers
    /// are declared, so an attacker whose blockers all leave combat stays blocked and does
    /// not trigger again. The player is the controller of the creature the object is.
    /// Deeproot Warrior's and Elvish Berserker's "becomes blocked", Gloom Sower's "becomes
    /// blocked by a creature", and Cave Tiger's "becomes blocked by a creature".
    ///
    /// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
    /// [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
    BecomesBlocked { by: Option<&'static Filter> },
    /// "Whenever [subject] blocks or becomes blocked", once for each declaration of blockers
    /// it takes part in when `by` is `None` ([CR 509.3a]): a "blocks" ability "generally
    /// triggers only once each combat for that creature, even if it blocks multiple
    /// creatures". With a filter, "blocks or becomes blocked by a [filter] creature": once for
    /// each opposing creature the filter accepts ([CR 509.3b]): a "blocks a creature" ability
    /// "triggers once for each attacking creature the creature with the ability blocks." The
    /// opposing creature is the trigger's
    /// object ("that creature"), and the player its controller. Ashmouth Hound's, Cockatrice's,
    /// Abomination's and bushido's.
    ///
    /// [CR 509.3a]: https://yawgatog.com/resources/magic-rules/#R5093a
    /// [CR 509.3b]: https://yawgatog.com/resources/magic-rules/#R5093b
    BlocksOrBecomesBlocked { by: Option<&'static Filter> },
    /// "Whenever [subject] attacks and isn't blocked", as blockers are declared, for an
    /// attacking creature no blocker was declared for ([CR 509.3g]): such an ability
    /// "triggers if no creatures are declared as blockers for that creature. It will trigger
    /// even if the creature was never declared as an attacker (for example, if it entered the
    /// battlefield attacking)." The creature is the trigger's object, and the player its
    /// controller. Murk Dwellers' and frenzy's (see CR 702.68a).
    ///
    /// [CR 509.3g]: https://yawgatog.com/resources/magic-rules/#R5093g
    AttacksAndIsntBlocked,
    /// "When the last [kind] counter is removed from [subject]": counters of that kind are
    /// removed and none is left, in whatever zone the object is. An object that changes zones
    /// loses its counters without any being removed, so that never triggers it. Suspend's
    /// "When the last time counter is removed from it" (see [CR 702.62a]), which works in exile
    /// ([`crate::Ability::in_zones`]), vanishing's, and a Siege's defense counters.
    ///
    /// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
    LastCounterRemoved(CounterKind),
    /// "Whenever one or more [kind] counters are removed from [subject]"
    /// ([`Trigger::counters_removed`]): once for all of those removed at one time.
    CountersRemoved(CounterKind),
    /// "Is dealt damage" seen from the recipient ([`DamageTaker`]): a permanent or a player is
    /// dealt damage, or a source deals damage to a player. `combat` limits it to combat damage
    /// ("is dealt combat damage"). An ability triggers once for each occurrence an event holds
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs.
    /// However, it can trigger repeatedly if one event contains multiple occurrences." All the
    /// combat damage of one step is one event ([CR 510.2]): "all combat damage that's been
    /// assigned is dealt simultaneously." Damage that was prevented was never dealt
    /// ([CR 603.2g]): "An event that's prevented or replaced won't trigger anything." Boros
    /// Reckoner, Screaming Nemesis, Dread.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    /// [CR 603.2g]: https://yawgatog.com/resources/magic-rules/#R6032g
    IsDealtDamage { to: DamageTaker, combat: bool },
    /// "Whenever [subject] is dealt N or more damage": a permanent the subject accepts is dealt at
    /// least this much damage at one time, combat damage or not. What several sources deal at once
    /// counts together, and what is dealt at different times does not ([CR 510.2]): "all combat
    /// damage that's been assigned is dealt simultaneously." Innocent Bystander.
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    IsDealtDamageAtLeast(u8),
    /// "Whenever [subject] becomes the target of a spell or ability [whose] control[s]." Like
    /// `BecomesTarget`, but it records the spell or ability that targeted, which effects name
    /// as [`crate::Objects::TriggeredOn`] ("that spell or ability"), and the player is its
    /// controller ("that player"). A spell is recorded as its object; an activated or triggered
    /// ability, which is no object, by its place on the stack. Ward's trigger
    /// ([`crate::Ability::ward`]), Frost Titan's and Kira, Great Glass-Spinner's.
    BecomesTargetOfSpellOrAbility,
    /// "Whenever [subject] becomes the target of a backup ability"
    /// ([`Trigger::becomes_target_of_backup`]).
    BecomesTargetOfBackupAbility,
    /// "When [subject] exploits a creature" (see CR 702.110b): the controller of an exploit
    /// ability sacrifices a creature as it resolves. The object is the creature sacrificed
    /// ("the exploited creature") and the player the exploit ability's controller. No game
    /// event matches it: [`crate::KeywordEffect::Exploit`] makes it trigger. Sidisi, Undead
    /// Vizier's and Colonel Autumn's "Whenever a creature you control exploits a creature".
    Exploits,
    /// [`TriggerEvent::Exploits`] of a creature the filter accepts, as it last existed.
    ExploitsMatching(&'static Filter),
    /// "When [whose] play [subject]" exiled with this (see CR 607.2a). Records no object.
    PlaysExiledWithThis,
    /// "Whenever [subject] trains" ([CR 702.149c]): "“When this creature trains” means “When a
    /// resolving training ability puts one or more +1/+1 counters on this creature.”" The object
    /// is the creature. No game event matches it: the training ability
    /// ([`crate::Ability::TRAINING`]) makes it trigger. Savior of Ollenbock.
    ///
    /// [CR 702.149c]: https://yawgatog.com/resources/magic-rules/#R702149c
    Trains,
    /// "Whenever [subject] attacks" in a declaration of attackers with as many creatures as
    /// the [`Declared`] says, counting the subject's: "attacks alone" ([CR 506.5]): "A creature
    /// attacks alone if it's the only creature declared as an attacker during the declare
    /// attackers step", or battalion's "Whenever this creature and at least two other creatures
    /// attack". Once for a declaration of attackers in which the subject's creature was
    /// declared and the count is right. A creature put onto the battlefield attacking was never
    /// declared, so it neither attacks nor counts. The player is the attacking player (`whose`),
    /// and the trigger's object is the creature, which effects name as
    /// [`crate::Objects::TriggeredOn`] ("that creature"). Exalted's
    /// ([`crate::Ability::exalted`]), Rafiq of the Many's, Boros Elite's and Glimmer Lens's.
    ///
    /// [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
    AttacksWith(Declared),
    /// "Whenever [subject] becomes tapped": a permanent the subject accepts turns from upright
    /// to sideways, by attacking, paying a {T} cost or an effect. A permanent that enters the
    /// battlefield tapped never became tapped ([CR 603.2e]): "An ability that triggers when a
    /// permanent “becomes tapped” or “becomes untapped” doesn't trigger if the permanent enters
    /// the battlefield in that state." The object is the permanent and the player its
    /// controller. Fallowsage's and Magda, Brazen Outlaw's.
    ///
    /// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
    ///
    /// [`Trigger::batched`], it is "whenever one or more [subject] become tapped": once for all
    /// that become tapped together, by a declaration of attackers, one instruction or the
    /// payment of one cost.
    BecomesTapped,
    /// [`TriggerEvent::BecomesTapped`], "if it isn't being declared as an attacker"
    /// ([`Trigger::becomes_tapped_not_attacking`]). Verity Circle's.
    BecomesTappedNotAttacking,
    /// "Whenever [whose] tap(s) an untapped [subject]" ([`Trigger::taps`]): the player is the one
    /// who tapped it, for the effect of a spell or ability its controller ([CR 608.2c]): "The
    /// controller of the spell or ability follows its instructions in the order written." Its own
    /// controller taps a permanent for a cost, for mana or to attack. The object is the permanent.
    /// [`Trigger::batched`] is "one or more untapped [subject]", only of an ability that triggers
    /// once each turn. Icewrought Sentry's and Sharae of Numbing Depths's.
    ///
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    Taps,
    /// "Whenever one or more [subject] are dealt excess noncombat damage", once for all the damage
    /// one instruction deals ([`Trigger::batched`]), or "whenever [subject] is", once for each:
    /// damage past what is lethal (see CR 120.10). Magmatic Galleon's and Fall of Cair Andros's.
    DealtExcessNoncombatDamage,
    /// "Whenever [subject] is dealt excess damage", in combat or not
    /// ([`Trigger::is_dealt_excess_damage`]).
    DealtExcessDamage,
    /// "Whenever you untap one or more [subject] during your untap step", always
    /// [`Trigger::batched`] and with [`Players::You`]: once for all that untap together
    /// ([CR 502.3]), with their number as [`crate::Amount::Carried`]. One that a stun counter or
    /// an effect keeps tapped does not count. The Millennium Calendar's.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    UntapsInUntapStep,
    /// [`TriggerEvent::Dies`], always [`Trigger::batched`], with the total power the permanents
    /// had as they last existed on the battlefield ([CR 603.10a]), or 0 if that is negative, as
    /// [`crate::Amount::Carried`]: "the total power of those creatures". The Skullspore Nexus's.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    DiesTotalingPower,
    /// "Whenever [subject] becomes untapped": a permanent the subject accepts turns from
    /// sideways to upright, in its controller's untap step or by an effect, never by entering
    /// the battlefield untapped (CR 603.2e). A stun counter removed instead of untapping
    /// replaced the untap, which then never happened. The object is the permanent and the
    /// player its controller. Hollowsage's trigger and Pain Seer's inspired ability
    /// ([`crate::Ability::inspired`]) listen for it.
    BecomesUntapped,
    /// "Whenever [whose] sacrifice [subject]" ([CR 701.21a]): "To sacrifice a permanent, its
    /// controller moves it from the battlefield directly to its owner's graveyard." Such an
    /// ability looks back in time (see [CR 603.10a]), so the subject is read against the
    /// permanent as it last existed on the battlefield, and the ability triggers even when its
    /// own source is sacrificed at the same time. A permanent a replacement effect moves
    /// elsewhere was still sacrificed. The object is the permanent and the player the one who
    /// sacrificed it. Fleshtaker's and Baloth Prime's.
    ///
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    Sacrifices,
    /// "Whenever [whose] commit a crime" ([CR 700.13]): "A player commits a crime as that
    /// player casts a spell, activates an ability, or puts a triggered ability on the stack and
    /// that spell or ability targets at least one opponent; at least one permanent, spell, or
    /// ability an opponent controls; and/or at least one card in an opponent's graveyard."
    /// Once for each spell or ability, however many such targets it has; a copy is never cast
    /// and commits none. The player is the criminal; the trigger has no object, since the
    /// crime event names only the player. No subject. Blood Hustler's and Magda, the
    /// Hoardmaster's.
    ///
    /// [CR 700.13]: https://yawgatog.com/resources/magic-rules/#R70013
    CommitsCrime,
    /// "Whenever [whose] cast or copy [subject]", a spell: as a player casts it, and as a copy
    /// of a spell is put on the stack under a player's control ([CR 707.10]): "To copy a spell,
    /// activated ability, or triggered ability means to put a copy of it onto the stack". The
    /// player is the caster or the copy's controller, and the trigger's object the spell or the
    /// copy. Each copy is an event of its own, so an effect that makes several copies triggers
    /// it once for each. Magecraft's ([`crate::Ability::magecraft`]): Witherbloom Apprentice, Archmage
    /// Emeritus.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    CastsOrCopies,
    /// "Whenever [whose] gain life": a player gains life, once for each life-gain event
    /// ([CR 119.9]): "Some triggered abilities are written, 'Whenever [a player] gains life,
    /// . . . .' Such abilities are treated as though they are written, 'Whenever a source
    /// causes [a player] to gain life, . . . .' If a player gains 0 life, no life gain event
    /// has occurred, and these abilities won't trigger." Each source with lifelink that deals
    /// damage causes its own event ([CR 702.15e]), and one that deals combat damage to several
    /// recipients at once causes one. No subject. The player is the one who gained life
    /// ("that player"), and the amount how much ("that much", [`crate::Amount::Carried`]).
    /// Ajani's Pridemate's "Whenever you gain life", Heliod, Sun-Crowned's and Archangel of
    /// Thune's.
    ///
    /// [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
    /// [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
    GainsLife,
    /// "Whenever [whose] get one or more {E}": a player gets counters of this kind, once for
    /// each time they get any, however many at once ([CR 603.2c]): "An ability triggers only
    /// once each time its trigger event occurs." The number is what they got after replacement
    /// effects ("that much", [`crate::Amount::Carried`]), and paying counters is no such
    /// event. No subject. The player is the one who got them. Aether Revolt's.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    GetsCounters(CounterKind),
    /// "Whenever [whose] loses life": a player loses life, once for each life loss event.
    /// Life lost to an effect ([CR 119.3]), to damage ([CR 119.2]): "Damage dealt to a player
    /// normally causes that player to lose that much life.", and to paying life ([CR 119.4]):
    /// "If a player pays life, the payment is subtracted from their life total; in other words,
    /// the player loses that much life." all count. A source's noncombat damage to a player is
    /// one event, and all the combat damage a player is dealt in one step is one, since it is
    /// dealt at once ([CR 510.2]): "all combat damage that's been assigned is dealt
    /// simultaneously." Losing 0 life is no event. No subject. The player is the one who lost
    /// life ("that player"), and the amount how much ("that much", [`crate::Amount::Carried`]).
    /// Exquisite Blood's and Bloodthirsty Conqueror's "Whenever an opponent loses life".
    ///
    /// [CR 119.2]: https://yawgatog.com/resources/magic-rules/#R1192
    /// [CR 119.3]: https://yawgatog.com/resources/magic-rules/#R1193
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    LosesLife,
    /// "Whenever one or more [whose] each lose exactly N life"
    /// ([`Trigger::opponents_lose_exact_life`]): once for each event in which any of the players
    /// lost exactly this much life in all, however many of them did ([CR 603.2c]): "An ability
    /// triggers only once each time its trigger event occurs." What a player loses to several
    /// sources that deal damage at the same time is one total ([CR 510.2]): "all combat damage
    /// that's been assigned is dealt simultaneously." A player who loses another amount in the
    /// same event neither triggers it nor stops it. N is 1 or more, since losing 0
    /// life is no event. No subject, and the trigger names no player, because it is about all of
    /// them together. Ob Nixilis, Captive Kingpin's.
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    LosesExactLife(u8),
    /// "When [whose] loses the game" ([CR 104.3]): a player has lost and is about to leave the
    /// game ([CR 104.3a], [CR 800.4a]). It triggers as that player leaves, so it does something
    /// only while two other players or more remain ([CR 104.2a]): "A player still in the game wins
    /// the game if that player's opponents have all left the game. This happens immediately and
    /// overrides all effects that would preclude that player from winning the game." No subject.
    /// The player is the one who lost. The ability of Shinryu, Transcendent Rival, whose player is
    /// the chosen one ([`Players::Chosen`](crate::Players::Chosen)).
    ///
    /// [CR 104.2a]: https://yawgatog.com/resources/magic-rules/#R1042a
    /// [CR 104.3]: https://yawgatog.com/resources/magic-rules/#R1043
    /// [CR 104.3a]: https://yawgatog.com/resources/magic-rules/#R1043a
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    PlayerLoses,
    /// "Whenever one or more [kind] counters are put on [subject]", or with `None` any kind of
    /// counter: counters put on a permanent, including those it is given as it enters
    /// ([CR 122.6]). Without [`Trigger::batched`] it triggers once for each counter put
    /// ("whenever a +1/+1 counter is put on"); batched, once for each permanent an
    /// instruction puts counters on, however many and of however many kinds.
    /// [`Trigger::whose`] is who puts them. The object is the permanent, the
    /// player its controller and the amount the number of counters put. Sharktocrab's and Emperor of Bones's
    /// ([`Trigger::counters_put`]).
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    CountersPut(Option<CounterKind>),
    /// "Whenever one or more [kind] counters are put on one or more [subject]"
    /// ([`Trigger::counters_put_on_any`]): once for all the permanents given counters at once.
    CountersPutOnAny(Option<CounterKind>),
    /// "When the twelfth hour counter is put on [subject]" ([`Trigger::counter_threshold`]):
    /// counters of the kind are put on the permanent, which had fewer than this many and now has
    /// at least as many.
    CounterThreshold { kind: CounterKind, threshold: u8 },
    /// "Whenever [whose] put one or more counters on a permanent or player"
    /// ([`Trigger::counters_put_anywhere`]): counters of any kind, put on a permanent
    /// ([`TriggerEvent::CountersPut`]) or got by a player. It triggers once for each permanent
    /// and each player given counters at one time, whatever kinds they were. The object is the
    /// permanent, none for a player, and the amount the number of counters.
    CountersPutAnywhere,
    /// "Whenever [subject] transforms into [name]" (see CR 701.27): the permanent turned over,
    /// and its face up now is the face that has the ability, so it triggers only on the
    /// transform to that face. The object is the permanent. Moonrage Brute's and the Crimson
    /// Vow werewolves', such as Howlpack Piper's. Of any permanent: [`Trigger::transforms`].
    Transforms,
    /// "Whenever [subject] enters or transforms into [name]": it enters the battlefield with
    /// the face that has the ability up, or it transforms to that face (see CR 701.27).
    /// Brutal Cathar's, Tovolar's Huntmaster's and Hound Tamer's.
    EntersOrTransformsInto,
    /// "Whenever [subject] enters transformed" ([`Trigger::enters_transformed`]).
    EntersTransformed,
    /// "Whenever the Ring tempts [whose]" (see CR 701.54a), with no creature to choose too (see
    /// CR 701.54d). The player is the one tempted. Sméagol, Helpful Guide's and Nazgûl's.
    RingTempts,
    /// "Whenever [whose] choose a creature as your Ring-bearer" (see CR 701.54a): as the Ring
    /// tempts them, the same creature again too, and never with no creature to choose. The object
    /// is the creature and the player the chooser. Call of the Ring's.
    ChoosesRingBearer,
    /// "When you cycle [subject]" and "whenever [whose] cycles [subject]" ([CR 702.29c]):
    /// "'When you cycle this card' means 'When you discard this card to pay an activation cost
    /// of a cycling ability.' These abilities trigger from whatever zone the card winds up in
    /// after it's cycled." Typecycling and landcycling are cycling. The subject is the cycled
    /// card ([`Subject::This`], or [`Subject::Another`] for "another card"), the player the
    /// cycler, the object the card as it now is and the amount the X paid in the cycling cost
    /// ([`crate::Amount::X`]). Shark Typhoon's and Decree of Justice's
    /// ([`crate::Ability::when_cycled`]), and Lightning Rift's ([`Trigger::cycles`]).
    ///
    /// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
    Cycles,
    /// "Whenever [whose] [act]" for any act of the set ([`Act`]): a player scries, surveils
    /// or searches their library; a creature crews, saddles or explores; a Vehicle or
    /// Mount becomes crewed or saddled; day becomes night or night becomes day. A scry or surveil triggers
    /// it once the whole process is done ([CR 701.22d]): "An ability that triggers whenever a
    /// player scries triggers after the process described in rule 701.22a is complete, even
    /// if some or all of those actions were impossible." The player is the one who acts (for
    /// day and night, the active player). The subject is [`Subject::A`] of
    /// [`Filter::Any`] for a player's act. Archivist of Oghma's, Dimir Spybug's.
    ///
    /// [CR 701.22d]: https://yawgatog.com/resources/magic-rules/#R70122d
    Acts(Acts),
    /// "Whenever [whose] expend N" ([CR 700.14]): "A player expends N if they pay a cost to
    /// cast a spell and the amount of mana that player spent this turn to cast spells prior
    /// to paying that cost was less than N and became at least N after paying that cost."
    /// N is 1 or more (the card check refuses 0). The player is the one who spent the mana;
    /// the subject is [`Subject::A`] of [`Filter::Any`]. Bark-Knuckle Boxer's and Junkblade
    /// Bruiser's "whenever you expend 4".
    ///
    /// [CR 700.14]: https://yawgatog.com/resources/magic-rules/#R70014
    Expends(u8),
    /// "Whenever [subject] and at least one other creature [filter] attack": matched once as
    /// attackers are declared, with `filter` evaluated against each other declared attacker
    /// (with `subject` as the source for [`crate::StatValue::SourcePower`]). Training
    /// ([CR 702.149a]) uses it with "with power greater than this creature's power": Gryff
    /// Rider, Hopeful Initiate and Torens, Fist of the Angels.
    ///
    /// [CR 702.149a]: https://yawgatog.com/resources/magic-rules/#R702149a
    AttacksWithOther(&'static Filter),
    /// "Whenever [whose] tap(s) [subject] for mana"
    /// ([CR 106.12a](https://yawgatog.com/resources/magic-rules/#R10612a),
    /// [CR 605.5a](https://yawgatog.com/resources/magic-rules/#R6055a)): a triggered ability
    /// that uses the stack and triggers when a `{T}` mana ability of `subject` resolves and
    /// produces mana (Manabarbs, Burning Earth, Zhur-Taa Druid). The player is the activator,
    /// and the object is the permanent tapped for mana.
    TappedForMana,
    /// "Whenever a mana ability of [subject] resolves" ([`Trigger::mana_ability_resolves`]): an
    /// activated mana ability of the permanent, with {T} in its cost or not ([CR 605.3b]), or a
    /// triggered one ([CR 605.4a]): "it resolves immediately after the mana ability that triggered
    /// it, without waiting for priority." An ability that makes no mana still resolves. The
    /// trigger is no mana ability itself, because it adds none (see CR 605.1b), so it uses the
    /// stack. The object is the permanent and the amount how much mana its ability produced
    /// ([`crate::Amount::Carried`]), after any effect that multiplies it, and without what the
    /// mana abilities of other permanents added. Tyvar the Bellicose's.
    ///
    /// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
    /// [CR 605.4a]: https://yawgatog.com/resources/magic-rules/#R6054a
    ManaAbilityResolves,
    /// "Whenever [whose] gains control of [subject] from [from]"
    /// ([`Trigger::control_changes`]): a permanent comes under the control of another of the
    /// game's players than before, however that came about. The players are who gained control
    /// of it ([`Trigger::whose`]) and who lost it ([`TriggerEvent::ControlChanges::from`]).
    ControlChanges { from: Players },
    /// "When you unlock this door" ([CR 709.5h]): "These abilities trigger when that permanent is
    /// given the appropriate unlocked designation, regardless of whether it was given that
    /// designation while entering the battlefield or after entering the battlefield." The door is
    /// the half that has the ability ([`Trigger::UNLOCKS_THIS_DOOR`]).
    ///
    /// [CR 709.5h]: https://yawgatog.com/resources/magic-rules/#R7095h
    UnlocksDoor,
    /// "Whenever [whose] fully unlock a Room" ([CR 709.5i]): "Such an ability triggers when that
    /// permanent has one of the two unlocked designations and gets the other, or when it has
    /// neither designation and gains both." The object is the Room
    /// ([`Trigger::fully_unlocks_room`]).
    ///
    /// [CR 709.5i]: https://yawgatog.com/resources/magic-rules/#R7095i
    FullyUnlocksRoom,
    /// "Whenever [subject] becomes attached to [to]" ([CR 603.2e]): "Some trigger events use the
    /// word “becomes” (for example, “becomes attached” or “becomes blocked”). These trigger only
    /// at the time the named event happens—they don’t trigger if that state already exists or
    /// retrigger if it persists." The subject is the Aura or Equipment. Moving onto another
    /// permanent and entering attached are such events, and attaching it to what it is already
    /// attached to is not (see CR 701.3b), nor is phasing in attached (see CR 702.26i). With
    /// `no_greater_mana_value`, the permanent's mana value must be "less than or equal to" the
    /// attachment's, compared as the event happens. The trigger's object is the permanent
    /// ([`crate::Objects::TriggeredOn`]), and [`crate::Objects::Carried`] is the attachment.
    /// Assimilation Aegis; Eriette, the Beguiler.
    ///
    /// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
    BecomesAttached {
        to: &'static Filter,
        no_greater_mana_value: bool,
    },
    /// "Whenever [whose] roll one or more dice" (CR 706.1): fires once per die-rolling event,
    /// carrying the highest non-ignored final result in the trigger's amount.
    RolledDice,
    /// "When [whose] roll a natural [n]" (CR 706.2): fires when a die-rolling event has a
    /// non-ignored natural result equal to `n`. Allowed in `Zone::Graveyard` (Critical Hit).
    RolledNatural(u8),
    /// "Whenever [whose] win a coin flip" (see CR 705.2): once for each flip won.
    WinsCoinFlip,
}
