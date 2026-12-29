//! Triggers: what a triggered ability triggers on, said as an event, the object it is about
//! and the player it happens to or who does it.

use crate::continuous::Draws;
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
mod definition;
mod delayed;
mod doors;
mod double_faced;
mod event;
mod identity;
mod library;
mod mana;
mod named;
mod permanent_state;
mod room;
mod subject;
mod watched;

pub use acts::{Act, Acts};
pub use attackers::Declared;
pub use cast_number::CastNumber;
pub use damage::{DamageTaker, Dealing, DealtTo};
pub use definition::Trigger;
pub use event::{Cause, PlayKind};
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
    /// entered from the stack. Batched ([`Trigger::batched`]), it is "Whenever one or more creatures
    /// enter, if one or more of them entered from exile or was cast from exile": a group with none
    /// never triggers it or uses up "only once each turn" (Extraordinary Journey). With an effect
    /// that names them ([`crate::Ability::names_entrants`]) it is "if they entered or were cast from
    /// a graveyard", and "them" is only those that did (Twilight Diviner). The "if" is part of the
    /// event, as where one came from never changes ([CR 603.4]): "it checks the stated condition again".
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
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
    /// Hypnotic Specter, Abyssal Specter, Stigma Lasher, Voracious Cobra and Kashi-Tribe Warriors.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    /// [CR 603.2g]: https://yawgatog.com/resources/magic-rules/#R6032g
    ///
    /// With `at_least`, "deals N or more damage" (Spinneret and Spiderling's "deals 4 or more
    /// damage"): it counts all the damage the source deals at one time, to every recipient
    /// ([CR 510.2]): "all combat damage that's been assigned is dealt simultaneously." So it
    /// triggers once for a combat damage step or an instruction, with the total. With
    /// [`DealtTo::Player`] it counts what the source deals to one player at one time, and triggers
    /// once for each player dealt enough ([`Trigger::deals_at_least_to_player`]).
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
    /// "Whenever [subject] phases in", once for each permanent (see CR 702.26c), which its
    /// controller's untap step does. The object is the permanent. King of the Oathbreakers.
    PhasesIn,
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
    /// "Whenever one or more [subject] are put into exile from [zones]", cards that move there
    /// together from any of the zones. The player is the owner of the library or graveyard: "from
    /// your library and/or your graveyard", whoever exiles them. It looks back in time
    /// ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)): "Some zone-change
    /// triggers look back in time. These are leaves-the-battlefield abilities, ... abilities that
    /// trigger when a card leaves a graveyard", so it is matched before they move, and a
    /// permanent exiled among them sees the others. The rule names no cards leaving a library,
    /// which are matched with the rest because one event may take cards from both. A token is no
    /// card ([CR 111.6](https://yawgatog.com/resources/magic-rules/#R1116)), so exiling only
    /// tokens triggers nothing. `check` accepts it only batched and from a library, a graveyard or
    /// the battlefield, or from every zone at once ([`ZoneSet::NOT_EXILE`]), and for one player
    /// only without the battlefield. Ketramose, Laelia.
    PutIntoExile { from: ZoneSet },
    /// "Whenever one or more [permanents] and/or [cards in a graveyard] are put into exile": as
    /// [`TriggerEvent::PutIntoExile`], but a token among them triggers it too, since a creature is
    /// a creature whether or not a card represents it
    /// ([CR 111.1](https://yawgatog.com/resources/magic-rules/#R1111)): "Some effects put tokens
    /// onto the battlefield. A token is a marker used to represent any permanent that isn't
    /// represented by a card." Kaya, Spirits' Justice. From the battlefield alone it may be about
    /// each permanent apart ([`Trigger::exiled_from_battlefield`]).
    ///
    /// The effect of either event can name the cards of that batch, in exile, as
    /// [`Objects::Carried`], and no token is among those.
    PermanentOrCardPutIntoExile { from: ZoneSet },
    /// "When [subject] dies or is put into exile": it goes from the battlefield to a graveyard
    /// or to exile, and to no other zone. It is a leaves-the-battlefield ability, which looks
    /// back in time ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)): "Some
    /// zone-change triggers look back in time. These are leaves-the-battlefield abilities". The
    /// object is the permanent and the player its controller, as [`TriggerEvent::Leaves`] has
    /// them. Syr Vondam, Sunstar Exemplar's. A delayed ability with it waits for the object it
    /// carries, as earthbend's does (see CR 701.66a).
    DiesOrExiled,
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
    /// "Whenever [subject] attacks and isn't blocked", as blockers are declared, for an
    /// attacking creature no blocker was declared for ([CR 509.3g]): such an ability
    /// "triggers if no creatures are declared as blockers for that creature. It will trigger
    /// even if the creature was never declared as an attacker (for example, if it entered the
    /// battlefield attacking)." The creature is the trigger's object, and the player its
    /// controller. Murk Dwellers' and frenzy's (see CR 702.68a). With [`Players::EachOpponent`]
    /// ([`Trigger::whose`]) it is "attacks a player and isn't blocked".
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
    /// dealt damage, or a source deals damage to a player. `dealing` selects which damage counts.
    /// An ability triggers once for each occurrence an event holds ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs.
    /// However, it can trigger repeatedly if one event contains multiple occurrences." All the
    /// combat damage of one step is one event ([CR 510.2]): "all combat damage that's been
    /// assigned is dealt simultaneously." Damage that was prevented was never dealt
    /// ([CR 603.2g]): "An event that's prevented or replaced won't trigger anything." Boros
    /// Reckoner, Screaming Nemesis, Dread.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    /// [CR 603.2g]: https://yawgatog.com/resources/magic-rules/#R6032g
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
    /// This was sacrificed during casting of a spell with this keyword.
    SacrificedWhileCasting(crate::ReducingKeyword),
    /// "Whenever [whose] commit a crime" ([CR 700.13]): "A player commits a crime as that
    /// player casts a spell, activates an ability, or puts a triggered ability on the stack and
    /// that spell or ability targets at least one opponent; at least one permanent, spell, or
    /// ability an opponent controls; and/or at least one card in an opponent's graveyard."
    /// Once for each spell or ability, however many such targets it has; a copy is never cast
    /// and commits none. The player is the criminal; the trigger has no object, since the
    /// crime event names only the player. No subject. Blood Hustler's and Magda, the Hoardmaster's.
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
    /// damage causes its own event ([CR 702.15e]), one for all it damages at once. No subject.
    /// The player is the one who gained life, and the amount how much
    /// ([`crate::Amount::Carried`]). Ajani's Pridemate's and Archangel of Thune's.
    ///
    /// [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
    /// [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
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
    /// it, without waiting for priority." The constructor says what the trigger keeps.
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
    /// "When [whose] roll a natural [n]" (CR 706.2): a natural result, not ignored, is `n`.
    RolledNatural(u8),
    /// "Whenever [whose] roll a [n] or higher" (CR 706.2): once for each final result kept.
    RolledAtLeast(u8),
    /// "Whenever [whose] win a coin flip" (see CR 705.2): once for each flip won.
    WinsCoinFlip,
    /// "Whenever [whose] lose a coin flip" (see CR 705.2): once for each flip lost.
    LosesCoinFlip,
    /// "Whenever [this]'s cumulative upkeep is paid" / "Whenever you pay [this]'s cumulative upkeep".
    CumulativeUpkeepPaid,
    /// "When a spell or ability an opponent controls causes you to discard this card"
    /// ([`Trigger::DISCARDED_BY_OPPONENT`]). [`Trigger::batched`], it is "whenever a spell or
    /// ability an opponent controls causes you to discard cards": once for all the cards of one
    /// instruction, which the effect may name ([`crate::Objects::TriggeredOn`]).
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
    /// The subject player milled at least one card in this instruction.
    MillsBatch,
}
