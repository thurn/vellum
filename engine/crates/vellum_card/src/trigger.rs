//! Triggers: what a triggered ability triggers on, said as an event, the object it is about
//! and the player it happens to or who does it.

use crate::continuous::Draws;
use crate::counter::CounterKind;
use crate::effect::{Condition, Players};
use crate::filter::Filter;
use crate::ids::{TurnStep, Zone, ZoneSet};

mod acts;
mod attackers;
mod blocking;
mod cast_number;
mod constructors;
mod counters;
mod damage;
mod definition;
mod delayed;
mod dice;
mod doors;
mod double_faced;
mod each_token;
mod event;
pub mod event_docs;
mod identity;
mod library;
mod mana;
mod named;
mod permanent_state;
mod room;
mod stickers;
mod subject;
mod watched;

pub use acts::{Act, Acts};
pub use attackers::Declared;
pub use cast_number::CastNumber;
pub use damage::{DamageTaker, Dealing, DealtTo, Exact};
pub use definition::Trigger;
pub use event::{Cause, PlayKind};
pub use mana::ManaEvent;
pub use room::Room;
pub use subject::Subject;

/// The event of a trigger: one of the kinds of event the engine raises. An entry names what
/// happens and never which object or player it happens to ([`Subject`], [`Players`]).
///
/// Two events are the same when they are the same entry, and for [`TriggerEvent::State`] the
/// same condition: the same static, compared by address, since a [`Condition`] has no
/// equality of its own.
#[derive(Clone, Copy, Debug)]
pub enum TriggerEvent {
    /// "When [subject] enters"
    /// ([CR 603.6a](https://yawgatog.com/resources/magic-rules/#R6036a)). For
    /// [`Players::Enchanted`] or [`Players::EachOpponent`] ([`Trigger::whose`]) it is "whenever
    /// [subject] enchanted player controls enters" or "an opponent controls", and the player who
    /// controlled it as it entered is [`Players::ThatPlayer`]. The subject's filter can say any
    /// other controller, or an opponent whom no effect names.
    Enters,
    /// A permanent entered the battlefield directly from the specified zone.
    EntersFrom(Zone),
    /// A permanent entered the battlefield from this zone, or was cast from it as a spell and
    /// entered from the stack, by [whose] where the trigger says. [Rules](event_docs#entersfromorcastfrom).
    EntersFromOrCastFrom(Zone),
    /// "When this enters, for each [kind] counter on it, ..." ([`Trigger::enters_counting`]): the
    /// permanent enters, and the ability carries how many counters of the kind are on it.
    EntersCounting(CounterKind),
    /// "Whenever [whose] play [subject]", a land: a player plays a land
    /// ([CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051)): "Playing a land is a
    /// special action ... the player simply puts the land onto the battlefield." Only a land
    /// played: one an effect puts onto the battlefield was not played
    /// ([CR 305.4](https://yawgatog.com/resources/magic-rules/#R3054)): "Effects may also allow
    /// players to “put” lands onto the battlefield. This isn't the same as “playing a land”".
    /// The player is the one who played it, who controls it as it enters. City of Traitors
    /// ("When you play another land"), Burgeoning and Horn of Greed say it.
    PlaysLand,
    /// "When [subject] enters untapped": it enters, and is untapped as it does. A permanent
    /// that enters tapped never triggers it, even if it untaps before the ability would
    /// trigger: an ability triggers as its event happens
    /// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)): "Whenever a game
    /// event or game state matches a triggered ability's trigger event, that ability
    /// automatically triggers."
    EntersUntapped,
    /// "Whenever [subject] enters without being played": an entry of any permanent but a land that a
    /// player just played ([CR 305.4](https://yawgatog.com/resources/magic-rules/#R3054)): "Effects
    /// may also allow players to “put” lands onto the battlefield. This isn't the same as “playing a
    /// land”". A land that an effect lets a player play is played, from whatever zone, and a token
    /// never is. It is the reverse of [`TriggerEvent::PlaysLand`]. Batched ([`Trigger::batched`]), it
    /// triggers once for all that one event puts there, whoever controls them. Deep Gnome Terramancer.
    EntersUnplayed,
    /// "Whenever [subject] enters from anywhere other than your hand": an entry from any other
    /// zone, another player's hand, or no zone at all, as a token's
    /// ([CR 603.6a](https://yawgatog.com/resources/magic-rules/#R6036a)): "Enters-the-battlefield
    /// abilities trigger when a permanent enters the battlefield." The subject says whose
    /// permanent. The Lost and the Damned.
    EntersFromOutsideHand,
    /// "Whenever a player puts [a permanent] onto the battlefield": the player is the one who put it
    /// there, whoever controls it ([`Trigger::whose`]).
    PutOntoBattlefieldBy,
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
    /// ([`Trigger::ENTERING_CAUSES_A_TRIGGER`]). With [`Cause::OwnEntry`], "[subject] entering
    /// causes a triggered ability of that creature to trigger"
    /// ([`Trigger::own_entry_causes_a_trigger`]). The event names the ability on the stack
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
    /// "Whenever [subject] becomes the target of a spell or ability".
    /// [Rules](event_docs#becomestarget).
    BecomesTarget,
    /// "Whenever [subject] mutates" ([CR 702.140d]): "An ability that triggers whenever a
    /// creature mutates triggers when a spell merges with a creature as a result of a
    /// resolving mutating creature spell." Every such ability of the merged permanent sees
    /// it, from its top card or from a card under it. The player is the spell's controller.
    ///
    /// [CR 702.140d]: https://yawgatog.com/resources/magic-rules/#R702140d
    Mutates,
    /// "When [condition]". [Rules](event_docs#state).
    State(&'static Condition),
    /// "Whenever [subject] deals [dealing] damage [to]". [Rules](event_docs#dealsdamage).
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
    /// A permanent, the object, just became renowned ([`Trigger::BECOMES_RENOWNED`]).
    BecomesRenowned,
    /// "Whenever [subject] fights": a creature was in a fight that took place (see CR 701.14a), even
    /// one that dealt no damage. Once for each creature, and once for one that fights itself. The
    /// object is the creature. Foe-Razer Regent.
    Fights,
    /// "When this card becomes plotted"
    /// ([CR 702.170c](https://yawgatog.com/resources/magic-rules/#R702170c)): "In addition to the
    /// plot special action, some spells and abilities cause a card in exile to become plotted." It
    /// triggers from exile however it became plotted, so its ability says `.in_zones(ZoneSet::EXILE)`.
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
    /// [`TriggerEvent::BecomesTargetOfSpellPermanent`] of a spell the filter accepts.
    BecomesTargetOfSpellPermanentOf(&'static Filter),
    /// [`TriggerEvent::BecomesTargetOfSpell`] of a spell the filter accepts: "an Aura spell".
    BecomesTargetOfSpellOf(&'static Filter),
    /// "Whenever [subject] becomes the target of an ability of a [filter]": an ability, never
    /// a spell, whose source the filter accepts. Skophos Maze-Warden's "an ability of a land
    /// you control named Labyrinth of Skophos". The player is the ability's controller.
    BecomesTargetOfAbilityOf(&'static Filter),
    /// "Whenever one or more [subject] become the target of an activated ability", once for each
    /// ability, however many of its targets they are. The player is the ability's controller.
    BecomeTargetOfActivatedAbility,
    /// "Whenever [subject] becomes the target of an ability that targets only it" (see CR 115.9c):
    /// an activated or triggered ability, never a spell, each of whose targets is that one object.
    /// The effect names the ability as [`Objects::TriggeredOn`], and the player is its controller.
    AbilityTargetingOnly,
    /// "Whenever you become the target of a spell or ability [whose] controls" (see CR 115.1), once for
    /// each. No subject. It records what [`TriggerEvent::BecomesTargetOfSpellOrAbility`] does, and
    /// [`Trigger::also`] joins that to it for "you or another permanent you control".
    YouBecomeTargetOfSpellOrAbility,
    /// "Whenever you become the target of a spell": a spell, never an ability, and otherwise as
    /// [`TriggerEvent::YouBecomeTargetOfSpellOrAbility`]. The object is the spell.
    YouBecomeTargetOfSpell,
    /// "Whenever a spell or ability is put onto the stack", copies included, once its targets are
    /// chosen ([`Trigger::PUT_ONTO_STACK`]). No subject. It records the spell or ability.
    PutOntoStack,
    /// "Whenever a player chooses one or more targets" ([`Trigger::CHOOSES_TARGETS`]).
    /// [Rules](event_docs#choosestargets).
    ChoosesTargets,
    /// "Whenever [subject] phases in", once for each permanent (see CR 702.26c), which its
    /// controller's untap step does. The object is the permanent. King of the Oathbreakers.
    PhasesIn,
    /// "Whenever one or more [subject] phase out" ([`Trigger::one_or_more_phase_out`]), or "when
    /// this creature phases out" ([`Trigger::PHASES_OUT`]). Either looks back in time
    /// (CR 603.10b).
    PhasesOut,
    /// "At the beginning of [whose] first [step] each turn" (see CR 500.6).
    FirstStep(TurnStep),
    /// A permanent becomes a particular Class level (see CR 717.2a).
    ClassLevel(u8),
    /// "Whenever [whose] cast [subject] from [zone]", the zone it occupied before casting.
    CastsFrom(Zone),
    /// "Whenever [whose] cast [subject] using teamwork" (see CR 702.194b), so never a copy of one
    /// (see CR 707.10). Virtual Assistant.
    CastUsingTeamwork,
    /// "Whenever [whose] play a card", "play a land or cast a spell", or "cast a spell",
    /// according to [the kind](PlayKind). [CR 701.18b]: "To play a card means to play that
    /// card as a land or to cast that card as a spell, whichever is appropriate." The zone
    /// is the one the object was in before it was played. The object is the land or spell,
    /// and the player is the one who played it. A copy put onto the stack without casting
    /// triggers none (see CR 707.10). [`ZoneSet::OUTSIDE_HAND`] is "other than your hand".
    ///
    /// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
    PlaysFrom { from: ZoneSet, kind: PlayKind },
    /// The event of a reflexive triggered ability, which no game event matches.
    /// [Rules](event_docs#reflexive).
    Reflexive,
    /// "When an exiled card enters under [whose] control this way", a delayed trigger that no
    /// object listens for ([`Trigger::returned_by_this`]). The object is the permanent.
    ReturnedByThis,
    /// "Whenever [subject] blocks". [Rules](event_docs#blocks).
    Blocks { what: Option<&'static Filter> },
    /// "Whenever [whose] become the monarch", from not being it (see CR 603.2e), or "take the
    /// initiative", even one who already had it (see CR 727.5).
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
    /// "When you reveal this card this way" (miracle, CR 702.94a). Written only as
    /// [`Trigger::MIRACLE`] on an ability that works from the hand.
    Miracle,
    /// "When you move your venture marker into this room", the trigger of the ability of the
    /// room it holds ([`crate::Ability::room`], see CR 309.4c). Venturing moves the marker and
    /// makes the room's ability trigger, so no object listens for it.
    Room(&'static Room),
    /// "When [subject] is put into [whose] graveyard from [zone]", or "from anywhere" when
    /// the zone is `None`. From the battlefield alone it looks back (see CR 603.10a).
    /// Otherwise it matches after the move, as most triggers do
    /// ([CR 603.10](https://yawgatog.com/resources/magic-rules/#R60310)): "Normally, objects that
    /// exist immediately after an event are checked to see if the event matched any trigger
    /// conditions". The player is the graveyard's owner. A card discarded into a graveyard is put
    /// into it too. Only a card matches after the move.
    PutIntoGraveyard { from: Option<Zone> },
    /// "Whenever [subject] is put into a graveyard from [zones]": as for
    /// [`TriggerEvent::PutIntoGraveyard`] (CR 603.10), with a set of origin zones.
    PutIntoGraveyardFrom(ZoneSet),
    /// "Whenever [subject] leaves [whose] graveyard", a card, for any zone: it looks back in
    /// time ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)): "Some
    /// zone-change triggers look back in time. These are ... abilities that trigger when a card
    /// leaves a graveyard". So it is matched before the card moves, against the card as it is in
    /// the graveyard. The player is the graveyard's owner.
    LeavesGraveyard,
    /// "When [subject] is put into [whose] hand from [whose] graveyard": as
    /// [`TriggerEvent::LeavesGraveyard`], of a card that goes to a hand, whatever puts it there
    /// ([`Trigger::RETURNED_FROM_GRAVEYARD_TO_HAND`]). A card goes to its owner's hand (CR 400.3).
    ReturnedFromGraveyardToHand,
    /// "Whenever one or more [subject] are put into exile from [zones]".
    /// [Rules](event_docs#putintoexile).
    PutIntoExile { from: ZoneSet },
    /// "Whenever one or more [permanents] and/or [cards in a graveyard] are put into exile".
    /// [Rules](event_docs#permanentorcardputintoexile).
    PermanentOrCardPutIntoExile { from: ZoneSet },
    /// "When [subject] dies or is put into exile": it goes from the battlefield to a graveyard
    /// or to exile, and to no other zone. It is a leaves-the-battlefield ability, which looks
    /// back in time ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)): "Some
    /// zone-change triggers look back in time. These are leaves-the-battlefield abilities". The
    /// object is the permanent and the player its controller, as [`TriggerEvent::Leaves`] has
    /// them. Syr Vondam, Sunstar Exemplar's. A delayed ability with it waits for the object it
    /// carries, as earthbend's does (see CR 701.66a).
    DiesOrExiled,
    /// "Dies or is put into the command zone": it goes from the battlefield to a graveyard, or
    /// to the command zone instead of a hand or library
    /// ([CR 903.9b](https://yawgatog.com/resources/magic-rules/#R9039b)): "If a commander would
    /// be put into its owner's hand or library from anywhere, its owner may put it into the
    /// command zone instead." One that died and then moved from the graveyard by the
    /// state-based action ([CR 903.9a](https://yawgatog.com/resources/magic-rules/#R9039a))
    /// triggered once, for the death. It looks back in time
    /// ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)). Reyhan, Last of the
    /// Abzan.
    DiesOrPutIntoCommandZone,
    /// A permanent leaves the battlefield for any zone but a graveyard: "leaves the battlefield
    /// without dying". [CR 700.4](https://yawgatog.com/resources/magic-rules/#R7004): "The term
    /// dies means “is put into a graveyard from the battlefield.”" It looks back in time (see
    /// [CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)). It may be batched.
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
    /// "Whenever [subject] becomes blocked". [Rules](event_docs#becomesblocked).
    BecomesBlocked { by: Option<&'static Filter> },
    /// "Whenever [subject] blocks or becomes blocked". [Rules](event_docs#blocksorbecomesblocked).
    BlocksOrBecomesBlocked { by: Option<&'static Filter> },
    /// "Whenever [subject] blocks or becomes blocked by one or more creatures", once for each
    /// declaration of blockers it takes part in, however many creatures are on the other side
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." The
    /// ability carries every attacker the subject blocked, or every creature that blocked it, which
    /// its effect names as [`crate::Objects::Carried`] ("those creatures"). It names no one
    /// creature and no player. The subject is this creature or the one this is attached to. Godsend.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    BlocksOrBecomesBlockedOnce,
    /// "Becomes blocked by [n] or more creatures" ([`Trigger::becomes_blocked_by_at_least`]).
    BecomesBlockedByAtLeast(u8),
    /// "Whenever [subject] attacks and isn't blocked". [Rules](event_docs#attacksandisntblocked).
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
    /// "Is dealt damage". [Rules](event_docs#isdealtdamage).
    IsDealtDamage { to: DamageTaker, dealing: Dealing },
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
    /// "Whenever a player or permanent becomes the target of an ability [whose] control[s]": once
    /// for each target of each ability, never of a spell (see CR 603.2e).
    PlayerOrPermanentBecomesTargetOfAbility,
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
    /// "When [whose] cast [subject] this way", "When they do": a card played under a permission that
    /// the static ability before it gives ([CR 603.11]). The object is the spell, or none for a
    /// land. [`crate::Trigger::plays_this_way`] makes it.
    ///
    /// [CR 603.11]: https://yawgatog.com/resources/magic-rules/#R60311
    PlaysThisWay,
    /// "Whenever [subject] trains" ([CR 702.149c]): "“When this creature trains” means “When a
    /// resolving training ability puts one or more +1/+1 counters on this creature.”" The object
    /// is the creature. No game event matches it: the training ability
    /// ([`crate::Ability::TRAINING`]) makes it trigger. Savior of Ollenbock.
    ///
    /// [CR 702.149c]: https://yawgatog.com/resources/magic-rules/#R702149c
    Trains,
    /// "Whenever [subject] evolves" ([CR 702.100b]), as its evolve ability ([`crate::Ability::evolve`])
    /// puts one or more +1/+1 counters on it ([`Trigger::EVOLVES`]). The object is the creature. No
    /// game event matches it, as none matches [`TriggerEvent::Trains`].
    ///
    /// [CR 702.100b]: https://yawgatog.com/resources/magic-rules/#R702100b
    Evolves,
    /// "Whenever [subject] mentors a creature" ([CR 702.134c]): a mentor ability of the subject
    /// resolves, whether or not it could put its counter. The object is the creature it targeted
    /// ("that creature"). No game event matches it, as none matches [`TriggerEvent::Trains`].
    ///
    /// [CR 702.134c]: https://yawgatog.com/resources/magic-rules/#R702134c
    Mentors,
    /// "Whenever [subject] attacks". [Rules](event_docs#attackswith).
    AttacksWith(Declared),
    /// "Whenever [subject] becomes tapped". [Rules](event_docs#becomestapped).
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
    /// “Trigger for the amount actually prevented to that player”
    /// ([`Trigger::damage_prevented_to`]).
    DamagePreventedTo(Players),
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
    /// "Whenever [whose] sacrifice [subject]". [Rules](event_docs#sacrifices).
    Sacrifices,
    /// This was sacrificed during casting of a spell with this keyword.
    SacrificedWhileCasting(crate::ReducingKeyword),
    /// "Whenever [whose] commit a crime". [Rules](event_docs#commitscrime).
    CommitsCrime,
    /// "Whenever [whose] cast or copy [subject]". [Rules](event_docs#castsorcopies).
    CastsOrCopies,
    /// "Whenever [whose] copy [subject]", a spell: the copies of [`TriggerEvent::CastsOrCopies`]
    /// alone. A copy of a card that is cast is no copy of a spell (see CR 707.12). The Twelfth Doctor.
    Copies,
    /// "Whenever [whose] gain life". [Rules](event_docs#gainslife).
    GainsLife,
    /// The same, caused by a spell the filter accepts ([`Trigger::gains_life_from_spell`]).
    GainsLifeFromSpell(&'static Filter),
    /// "Whenever [whose] get one or more {E}": a player gets counters of this kind, once for
    /// each time they get any, however many at once ([CR 603.2c]): "An ability triggers only
    /// once each time its trigger event occurs." The number is what they got after replacement
    /// effects ("that much", [`crate::Amount::Carried`]), and paying counters is no such
    /// event. No subject. The player is the one who got them. Aether Revolt's.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    GetsCounters(CounterKind),
    /// "Whenever [whose] loses life" ([`Trigger::loses_life`], which says what counts as one loss).
    LosesLife,
    /// "Whenever one or more [whose] each lose exactly N life"
    /// ([`Trigger::opponents_lose_exact_life`]).
    LosesExactLife(u8),
    /// "When [whose] loses the game". [Rules](event_docs#playerloses).
    PlayerLoses,
    /// "Whenever one or more [kind] counters are put on [subject]".
    /// [Rules](event_docs#countersput).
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
    /// "When you cycle [subject]". [Rules](event_docs#cycles).
    Cycles,
    /// "Whenever [whose] [act]". [Rules](event_docs#acts).
    Acts(Acts),
    /// What a player or a permanent does with mana ([`ManaEvent`]).
    Mana(ManaEvent),
    /// "Whenever [subject] and at least one other creature [filter] attack": matched once as
    /// attackers are declared, with `filter` evaluated against each other declared attacker
    /// (with `subject` as the source for [`crate::StatValue::SourcePower`]), as training asks
    /// ([CR 702.149a](https://yawgatog.com/resources/magic-rules/#R702149a)). Gryff Rider.
    AttacksWithOther(&'static Filter),
    /// "Whenever [subject] and at least [n] [filter] attack" ([`Trigger::attacks_with_at_least`]).
    AttacksWithAtLeast(u8, &'static Filter),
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
    /// "Whenever [whose] fully unlock a Room" (CR 709.5i): the object is the Room
    /// ([`Trigger::fully_unlocks_room`]).
    FullyUnlocksRoom,
    /// "Whenever [subject] becomes attached to [to]" (CR 603.2e): moving onto another permanent or
    /// entering attached, not staying so (CR 701.3b) or phasing in (CR 702.26i). Its object is the
    /// host ([`crate::Objects::TriggeredOn`]); [`crate::Objects::Carried`] is the attachment.
    BecomesAttached {
        to: &'static Filter,
        no_greater_mana_value: bool,
    },
    /// "When [subject] enters attached to [host]", the object ([`crate::Objects::TriggeredOn`]).
    EntersAttached(&'static Filter),
    /// The attachment became unattached from a permanent. The triggering object is the former host.
    BecomesUnattached,
    /// "Whenever [whose] roll one or more dice" (CR 706.1): carries the highest non-ignored result.
    RolledDice,
    /// [`TriggerEvent::RolledDice`] whose [`crate::Amount::Carried`] is the whole result of the
    /// roll: the total of the dice one instruction had the player keep, with its modifiers.
    DiceKept,
    /// "When [whose] roll a natural [n]" (CR 706.2): a natural result, not ignored, is `n`.
    RolledNatural(u8),
    /// "Whenever [whose] roll a die's highest natural result" (CR 706.2): a retained die showed its
    /// highest face, before any modifier. Once for each such die, even of one group.
    NaturalMaximum,
    /// "Whenever [whose] roll a [n] or higher" (CR 706.2): once for each final result kept.
    RolledAtLeast(u8),
    /// "Whenever [whose] roll a [n]" (CR 706.2): once for each die kept whose final result, after
    /// every modifier, is exactly `n`. [`crate::Amount::DieResult`] is that result.
    RolledValue(u8),
    /// "Whenever [whose] roll a 1 or 2" (CR 706.2): once for each die kept whose final result is
    /// from `min` to `max`, both included. [`crate::Amount::DieResult`] is that result.
    RolledDieInRange { min: i64, max: i64 },
    /// "Whenever [whose] roll your third die each turn": for the one die kept that is the player's
    /// `n`th of the turn, even in the middle of a roll of several dice.
    /// [`crate::Amount::DieResult`] is its result. A die ignored was never rolled (CR 706.6).
    RolledNthDie(u8),
    /// "Whenever [whose] roll a die" (CR 706.1): once for each die kept, where
    /// [`TriggerEvent::RolledDice`] is once for all the dice of one roll.
    /// [`crate::Amount::DieResult`] is its result.
    RollsDie,
    /// "Whenever [whose] win a coin flip" (see CR 705.2): once for each flip won.
    WinsCoinFlip,
    /// "Whenever [whose] lose a coin flip" (see CR 705.2): once for each flip lost.
    LosesCoinFlip,
    /// "Whenever [this]'s cumulative upkeep is paid" / "Whenever you pay [this]'s cumulative upkeep".
    CumulativeUpkeepPaid,
    /// "When a player doesn't pay [this]'s cumulative upkeep": raised as the player declines or can't
    /// pay, before the sacrifice (see CR 702.24a). Heart of Bogardan.
    CumulativeUpkeepUnpaid,
    /// "You may pay [cost] any time you could cast an instant. If you do, [effect]"
    /// ([`Trigger::paid_action`]): no event triggers it, and paying carries out its effect at once.
    PaidAction,
    /// "When a spell or ability an opponent controls causes you to discard this card"
    /// ([`Trigger::DISCARDED_BY_OPPONENT`]). [`Trigger::batched`], it is "whenever a spell or
    /// ability an opponent controls causes you to discard cards": once for all the cards of one
    /// instruction, which the effect may name ([`crate::Objects::TriggeredOn`]). For one card, the
    /// player is the opponent who controls that spell or ability: "that player loses 5 life".
    DiscardedByOpponent,
    /// "Whenever you reveal [subject] this way", as the first card you draw in a turn.
    RevealFirstDraw,
    /// Compulsory reveal of the first card drawn on each of your turns (CR 121.1, 603.2, 701.20a).
    RevealFirstDrawOnYourTurn,
    /// [`TriggerEvent::RevealFirstDrawOnYourTurn`] on every player's turn.
    RevealFirstDrawEachTurn,
    /// "When the creature it haunts dies" (CR 702.55b, CR 702.55c).
    HauntedCreatureDies,
    /// "When this spell is put into a graveyard during its resolution" (CR 702.55a).
    PutIntoGraveyardByResolving,
    /// Whenever [subject] is destroyed by a spell or ability an opponent controls; names that opponent.
    DestroyedByOpponentSpellOrAbility,
    /// "Whenever [subject] is destroyed" ([`Trigger::destroyed`]), by an instruction to destroy it,
    /// by lethal damage or by damage from a source with deathtouch
    /// ([CR 701.8b](https://yawgatog.com/resources/magic-rules/#R7018b)). One that regenerated or that
    /// is indestructible was not destroyed, and neither was one put into a graveyard in another way,
    /// such as by a sacrifice.
    Destroyed,
    /// "Whenever a spell or ability an opponent controls causes [subject] to be put into [whose]
    /// graveyard from the battlefield".
    PutIntoGraveyardByOpponent,
    /// "When the chosen player draws a card with the chosen name".
    DrawsChosenName,
    /// "Whenever one or more opponents lose life" (CR 603.2c): once for a simultaneous loss by any
    /// number of opponents. Reuses `EventKind::LifeLostExactly` batching.
    OpponentsLostLifeTogether,
    /// "Whenever one or more [filter] deal combat damage to one or more players" (CR 510.2, 603.2c):
    /// one event across all players dealt combat damage in this step.
    CombatDamageToPlayersTogether(&'static Filter),
    /// One event per simultaneous combat damage step to any opponents, carrying all dealing sources.
    OpponentsHitTogether,
    /// State trigger (CR 603.8) checked for each permanent matching `filter`; names that permanent.
    PermanentState {
        filter: &'static Filter,
        condition: &'static Condition,
    },
    /// A card moved to a library from any zone.
    PutIntoLibrary,
    /// A card moved to the command zone from another zone ([`Trigger::put_into_command_zone`]).
    PutIntoCommandZone,
    /// Damage or a loss of life that is exactly a number ([`Exact`]).
    Exactly(Exact),
    /// "Whenever a spell or ability [by] control causes one or more cards to be exiled from
    /// [whose] library" ([`Trigger::exiled_from_library`]): once for each library.
    ExiledFromLibrary { by: Players },
    /// "Whenever one or more cards are put into exile from your hand or a spell or ability you
    /// control exiles one or more permanents from the battlefield"
    /// ([`Trigger::exiled_from_hand_or_by_you`]): once for all that is exiled at one time.
    ExiledFromHandOrByYou,
    /// The subject player milled at least one card in this instruction.
    MillsBatch,
    /// "Whenever players finish voting": once per completed ballot, after any reveal.
    VotingFinished,
    /// An Attraction entered the battlefield as a player opened it ([`Trigger::opens_attraction`]).
    OpenedAttraction,
    /// An Attraction a player controls was visited ([`Trigger::visits`]).
    Visited,
    /// A player rolled to visit their Attractions, whether or not the roll visited one
    /// ([`Trigger::rolls_to_visit`]).
    VisitRoll,
    /// A player claimed the prize of an Attraction ([`Trigger::claims_prize`]).
    ClaimedPrize,
}
