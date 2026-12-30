//! The full rules of the variants of [`TriggerEvent`](super::TriggerEvent) that need more than a
//! line, one section for each variant. The module holds no code: the variants' doc comments link
//! here so that the enum stays short.
//!
//! # `EntersFromOrCastFrom`
//!
//! A permanent entered the battlefield from this zone, or was cast from it as a spell and
//! entered from the stack. Batched ([`Trigger::batched`]), it is "Whenever one or more creatures
//! enter, if one or more of them entered from exile or was cast from exile": a group with none
//! never triggers it or uses up "only once each turn" (Extraordinary Journey). With an effect
//! that names them ([`crate::Ability::names_entrants`]) it is "if they entered or were cast from
//! a graveyard", and "them" is only those that did (Twilight Diviner). The "if" is part of the
//! event, as where one came from never changes ([CR 603.4]): "it checks the stated condition again".
//!
//! # `PlaysLand`
//!
//! "Whenever [whose] play [subject]", a land: a player plays a land
//! ([CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051)): "Playing a land is a
//! special action ... the player simply puts the land onto the battlefield." Only a land
//! played: one an effect puts onto the battlefield was not played
//! ([CR 305.4](https://yawgatog.com/resources/magic-rules/#R3054)): "Effects may also allow
//! players to “put” lands onto the battlefield. This isn't the same as “playing a land”".
//! The player is the one who played it, who controls it as it enters. City of Traitors
//! ("When you play another land"), Burgeoning and Horn of Greed say it.
//!
//! # `EntersAttacking`
//!
//! "Whenever [subject] enters attacking" ([`Trigger::enters_attacking`]): a permanent is put
//! onto the battlefield attacking. It was never declared as an attacker, so "whenever
//! [subject] attacks" does not trigger on it ([CR 508.4]): "Such creatures are "attacking"
//! but, for the purposes of trigger events and effects, they never "attacked."" One that an
//! effect would have enter attacking but that attacks nothing (see CR 508.4a) enters without
//! attacking. The object is the permanent. Arni Metalbrow's.
//!
//! # `Discards`
//!
//! "Whenever [whose] discard [subject]", a card: once for each card discarded
//! ([CR 603.2c](https://yawgatog.com/resources/magic-rules/#R6032c)): "An ability triggers
//! only once each time its trigger event occurs. However, it can trigger repeatedly if one
//! event contains multiple occurrences." The discarding player is the card's owner
//! ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)): "To discard a card,
//! move it from its owner's hand to that player's graveyard." [`Trigger::batched`], it is
//! "discard one or more [subject]", once for all the cards discarded together, and its amount
//! is how many of them the subject accepts.
//!
//! # `BecomesTarget`
//!
//! "Whenever [subject] becomes the target of a spell or ability" ([CR 603.2e]): "Some
//! trigger events use the word 'becomes' ... These trigger only at the time the named
//! event happens". It happens as a spell or ability is put on the stack with the object
//! among its targets: a spell's targets are chosen as it is cast ([CR 115.1a]), an
//! activated ability's as it is activated, and a triggered ability's as it is put on the
//! stack. Once for each spell or ability, however many of its targets the object is. The
//! player is the spell's or ability's controller.
//!
//! # `State`
//!
//! "When [condition]": a state trigger ([CR 603.8]): "Some triggered abilities trigger when
//! a game state (such as a player controlling no permanents of a particular card type) is
//! true, rather than triggering when an event occurs. These abilities trigger as soon as the
//! game state matches the condition." The condition is read for the ability's controller and
//! object, as an intervening "if" is, and only as it triggers: "A state-triggered ability
//! doesn't trigger again until the ability has resolved, has been countered, or has
//! otherwise left the stack." No subject.
//!
//! # `DealsDamage`
//!
//! "Whenever [subject] deals [dealing] damage [to]": a source dealing damage
//! ([CR 120.1]): "An object that deals damage is the source of that damage." `dealing` says
//! whether combat damage, noncombat damage or either counts, and `to` whom it is dealt
//! ([`DealtTo`]), which also says what the trigger's object and player are. Damage that was
//! prevented was never dealt ([CR 603.2g]): "An event that's prevented or replaced won't
//! trigger anything." Each recipient of each event of damage is an occurrence, so a creature
//! blocked by two creatures that deals combat damage to both triggers "deals combat damage
//! to a creature" twice, and one with double strike triggers in both combat damage steps.
//! Hypnotic Specter, Abyssal Specter, Stigma Lasher, Voracious Cobra and Kashi-Tribe Warriors.
//!
//! With `at_least`, "deals N or more damage" (Spinneret and Spiderling's "deals 4 or more
//! damage"): it counts all the damage the source deals at one time, to every recipient
//! ([CR 510.2]): "all combat damage that's been assigned is dealt simultaneously." So it
//! triggers once for a combat damage step or an instruction, with the total. With
//! [`DealtTo::Player`] it counts what the source deals to one player at one time, and triggers
//! once for each player dealt enough ([`Trigger::deals_at_least_to_player`]).
//!
//! With `exactly_toughness`, "deals noncombat damage to a creature equal to that creature's
//! toughness" ([`Trigger::deals_damage_equal_to_toughness`]).
//!
//! # `PlaysFrom`
//!
//! "Whenever [whose] play a card", "play a land or cast a spell", or "cast a spell",
//! according to [the kind](PlayKind). [CR 701.18b]: "To play a card means to play that
//! card as a land or to cast that card as a spell, whichever is appropriate." The zone
//! is the one the object was in before it was played. The object is the land or spell,
//! and the player is the one who played it. A copy put onto the stack without casting
//! triggers none (see CR 707.10). [`ZoneSet::OUTSIDE_HAND`] is "other than your hand".
//!
//! # `Reflexive`
//!
//! The event of a reflexive triggered ability, which no game event matches: an
//! [`crate::Effect::Reflexive`] of its face makes it trigger as that instruction is
//! carried out ([CR 603.12]): "These reflexive triggered abilities follow the rules for
//! delayed triggered abilities (see rule 603.7), except that they're checked immediately
//! after being created and trigger based on whether the trigger event or events occurred
//! earlier during the resolution of the spell or ability that created them." Written only
//! as [`Trigger::REFLEXIVE`], which is delayed, so no object has it printed.
//!
//! # `Blocks`
//!
//! "Whenever [subject] blocks" when `what` is `None`: once for each creature declared as a
//! blocker, even if it blocks several attackers (see CR 509.3a). The object is the blocker.
//! With a filter, "blocks a [filter] creature": once for each attacking creature the filter
//! accepts ([CR 509.3b]): "An ability that reads “Whenever [a creature] blocks a creature,
//! . . .” triggers once for each attacking creature the creature with the ability blocks."
//! The attacker is read as blockers are declared, so one that gains or loses flying later
//! changes nothing. That attacker is the trigger's object ("that creature"), and the player
//! its controller. Skystinger's "blocks a creature with flying".
//!
//! # `PutIntoExile`
//!
//! "Whenever one or more [subject] are put into exile from [zones]", cards that move there
//! together from any of the zones. The player is the owner of the library or graveyard: "from
//! your library and/or your graveyard", whoever exiles them. It looks back in time
//! ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)): "Some zone-change
//! triggers look back in time. These are leaves-the-battlefield abilities, ... abilities that
//! trigger when a card leaves a graveyard", so it is matched before they move, and a
//! permanent exiled among them sees the others. The rule names no cards leaving a library,
//! which are matched with the rest because one event may take cards from both. A token is no
//! card ([CR 111.6](https://yawgatog.com/resources/magic-rules/#R1116)), so exiling only
//! tokens triggers nothing. `check` accepts it only batched and from a library, a graveyard or
//! the battlefield, or from every zone at once ([`ZoneSet::NOT_EXILE`]), and for one player
//! only without the battlefield. Ketramose, Laelia.
//!
//! # `PermanentOrCardPutIntoExile`
//!
//! "Whenever one or more [permanents] and/or [cards in a graveyard] are put into exile": as
//! [`TriggerEvent::PutIntoExile`], but a token among them triggers it too, since a creature is
//! a creature whether or not a card represents it
//! ([CR 111.1](https://yawgatog.com/resources/magic-rules/#R1111)): "Some effects put tokens
//! onto the battlefield. A token is a marker used to represent any permanent that isn't
//! represented by a card." Kaya, Spirits' Justice. From the battlefield alone it may be about
//! each permanent apart ([`Trigger::exiled_from_battlefield`]).
//!
//! The effect of either event can name the cards of that batch, in exile, as
//! [`Objects::Carried`], and no token is among those.
//!
//! # `ReturnedToHand`
//!
//! "When [subject] is returned to hand": a permanent, token or card, goes from the battlefield
//! to its owner's hand, whoever's hand that is and for whatever reason, a cost among them. A
//! card that goes to a hand from another zone is no permanent. It looks back in time (see
//! [CR 603.10a]), and may be batched: "whenever one or more noncreature permanents are
//! returned to hand". The object is the permanent and the player its controller, as
//! [`TriggerEvent::Leaves`] has them. Tameshi, Reality Architect.
//!
//! # `ExiledToCraft`
//!
//! "When [subject] is exiled from the battlefield while you're activating a craft ability":
//! as one of its materials, as the permanent with the ability, or by a mana ability its
//! player activates to pay for it. It looks back in time (see [CR 603.10a]), and goes on the
//! stack above the craft ability, the next time a player would receive priority (see
//! [CR 603.3]). A card exiled from a graveyard does not trigger it. Market Gnome.
//!
//! # `BecomesBlocked`
//!
//! "Whenever [subject] becomes blocked", an attacking creature, when `by` is `None`: once
//! however many creatures block it ([CR 509.3c]): such an ability "generally triggers only
//! once each combat for that creature, even if it's blocked by multiple creatures". With a
//! filter, "becomes blocked by a [filter] creature": once for each blocking creature the
//! filter accepts ([CR 509.3d]): such an ability "triggers once for each creature that
//! blocks the specified creature." That blocker is the
//! trigger's object, which effects name as [`crate::Objects::TriggeredOn`] ("that
//! creature"); with no filter the object is the attacker. Both trigger only as blockers
//! are declared, so an attacker whose blockers all leave combat stays blocked and does
//! not trigger again. The player is the controller of the creature the object is.
//! Deeproot Warrior's and Elvish Berserker's "becomes blocked", Gloom Sower's "becomes
//! blocked by a creature", and Cave Tiger's "becomes blocked by a creature".
//!
//! # `BlocksOrBecomesBlocked`
//!
//! "Whenever [subject] blocks or becomes blocked", once for each declaration of blockers
//! it takes part in when `by` is `None` ([CR 509.3a]): a "blocks" ability "generally
//! triggers only once each combat for that creature, even if it blocks multiple
//! creatures". With a filter, "blocks or becomes blocked by a [filter] creature": once for
//! each opposing creature the filter accepts ([CR 509.3b]): a "blocks a creature" ability
//! "triggers once for each attacking creature the creature with the ability blocks." The
//! opposing creature is the trigger's
//! object ("that creature"), and the player its controller. Ashmouth Hound's, Cockatrice's,
//! Abomination's and bushido's.
//!
//! # `BlocksOrBecomesBlockedOnce`
//!
//! "Whenever [subject] blocks or becomes blocked by one or more creatures", once for each
//! declaration of blockers it takes part in, however many creatures are on the other side
//! ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." The
//! ability carries every attacker the subject blocked, or every creature that blocked it, which
//! its effect names as [`crate::Objects::Carried`] ("those creatures"). It names no one
//! creature and no player. The subject is this creature or the one this is attached to. Godsend.
//!
//! # `AttacksAndIsntBlocked`
//!
//! "Whenever [subject] attacks and isn't blocked", as blockers are declared, for an
//! attacking creature no blocker was declared for ([CR 509.3g]): such an ability
//! "triggers if no creatures are declared as blockers for that creature. It will trigger
//! even if the creature was never declared as an attacker (for example, if it entered the
//! battlefield attacking)." The creature is the trigger's object, and the player its
//! controller. Murk Dwellers' and frenzy's (see CR 702.68a). With [`Players::EachOpponent`]
//! ([`Trigger::whose`]) it is "attacks a player and isn't blocked".
//!
//! # `IsDealtDamage`
//!
//! "Is dealt damage" seen from the recipient ([`DamageTaker`]): a permanent or a player is
//! dealt damage, or a source deals damage to a player. `dealing` selects which damage counts.
//! An ability triggers once for each occurrence an event holds ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs.
//! However, it can trigger repeatedly if one event contains multiple occurrences." All the
//! combat damage of one step is one event ([CR 510.2]): "all combat damage that's been
//! assigned is dealt simultaneously." Damage that was prevented was never dealt
//! ([CR 603.2g]): "An event that's prevented or replaced won't trigger anything." Boros
//! Reckoner, Screaming Nemesis, Dread.
//!
//! # `AttacksWith`
//!
//! "Whenever [subject] attacks" in a declaration of attackers with as many creatures as
//! the [`Declared`] says, counting the subject's: "attacks alone" ([CR 506.5]): "A creature
//! attacks alone if it's the only creature declared as an attacker during the declare
//! attackers step", or battalion's "Whenever this creature and at least two other creatures
//! attack". Once for a declaration of attackers in which the subject's creature was
//! declared and the count is right. A creature put onto the battlefield attacking was never
//! declared, so it neither attacks nor counts. The player is the attacking player (`whose`),
//! and the trigger's object is the creature, which effects name as
//! [`crate::Objects::TriggeredOn`] ("that creature"). Exalted's
//! ([`crate::Ability::exalted`]), Rafiq of the Many's, Boros Elite's and Glimmer Lens's.
//!
//! # `BecomesTapped`
//!
//! "Whenever [subject] becomes tapped": a permanent the subject accepts turns from upright
//! to sideways, by attacking, paying a {T} cost or an effect. A permanent that enters the
//! battlefield tapped never became tapped ([CR 603.2e]): "An ability that triggers when a
//! permanent “becomes tapped” or “becomes untapped” doesn't trigger if the permanent enters
//! the battlefield in that state." The object is the permanent and the player its
//! controller. Fallowsage's and Magda, Brazen Outlaw's.
//!
//! [`Trigger::batched`], it is "whenever one or more [subject] become tapped": once for all
//! that become tapped together, by a declaration of attackers, one instruction or the
//! payment of one cost.
//!
//! # `Taps`
//!
//! "Whenever [whose] tap(s) an untapped [subject]" ([`Trigger::taps`]): the player is the one
//! who tapped it, for the effect of a spell or ability its controller ([CR 608.2c]): "The
//! controller of the spell or ability follows its instructions in the order written." Its own
//! controller taps a permanent for a cost, for mana or to attack. The object is the permanent.
//! [`Trigger::batched`] is "one or more untapped [subject]", only of an ability that triggers
//! once each turn. Icewrought Sentry's and Sharae of Numbing Depths's.
//!
//! # `Sacrifices`
//!
//! "Whenever [whose] sacrifice [subject]" ([CR 701.21a]): "To sacrifice a permanent, its
//! controller moves it from the battlefield directly to its owner's graveyard." Such an
//! ability looks back in time (see [CR 603.10a]), so the subject is read against the
//! permanent as it last existed on the battlefield, and the ability triggers even when its
//! own source is sacrificed at the same time. A permanent a replacement effect moves
//! elsewhere was still sacrificed. The object is the permanent and the player the one who
//! sacrificed it. Fleshtaker's and Baloth Prime's.
//!
//! # `CommitsCrime`
//!
//! "Whenever [whose] commit a crime" ([CR 700.13]): "A player commits a crime as that
//! player casts a spell, activates an ability, or puts a triggered ability on the stack and
//! that spell or ability targets at least one opponent; at least one permanent, spell, or
//! ability an opponent controls; and/or at least one card in an opponent's graveyard."
//! Once for each spell or ability, however many such targets it has; a copy is never cast
//! and commits none. The player is the criminal; the trigger has no object, since the
//! crime event names only the player. No subject. Blood Hustler's and Magda, the Hoardmaster's.
//!
//! # `CastsOrCopies`
//!
//! "Whenever [whose] cast or copy [subject]", a spell: as a player casts it, and as a copy
//! of a spell is put on the stack under a player's control ([CR 707.10]): "To copy a spell,
//! activated ability, or triggered ability means to put a copy of it onto the stack". The
//! player is the caster or the copy's controller, and the trigger's object the spell or the
//! copy. Each copy is an event of its own, so an effect that makes several copies triggers
//! it once for each. Magecraft's ([`crate::Ability::magecraft`]): Witherbloom Apprentice, Archmage
//! Emeritus.
//!
//! # `GainsLife`
//!
//! "Whenever [whose] gain life": a player gains life, once for each life-gain event
//! ([CR 119.9]): "Some triggered abilities are written, 'Whenever [a player] gains life,
//! . . . .' Such abilities are treated as though they are written, 'Whenever a source
//! causes [a player] to gain life, . . . .' If a player gains 0 life, no life gain event
//! has occurred, and these abilities won't trigger." Each source with lifelink that deals
//! damage causes its own event ([CR 702.15e]), one for all it damages at once. No subject.
//! The player is the one who gained life, and the amount how much
//! ([`crate::Amount::Carried`]). Ajani's Pridemate's and Archangel of Thune's.
//!
//! # `PlayerLoses`
//!
//! "When [whose] loses the game" ([CR 104.3]): a player has lost and is about to leave the
//! game ([CR 104.3a], [CR 800.4a]). It triggers as that player leaves, so it does something
//! only while two other players or more remain ([CR 104.2a]): "A player still in the game wins
//! the game if that player's opponents have all left the game. This happens immediately and
//! overrides all effects that would preclude that player from winning the game." No subject.
//! The player is the one who lost. The ability of Shinryu, Transcendent Rival, whose player is
//! the chosen one ([`Players::Chosen`](crate::Players::Chosen)).
//!
//! # `CountersPut`
//!
//! "Whenever one or more [kind] counters are put on [subject]", or with `None` any kind of
//! counter: counters put on a permanent, including those it is given as it enters
//! ([CR 122.6]). Without [`Trigger::batched`] it triggers once for each counter put
//! ("whenever a +1/+1 counter is put on"); batched, once for each permanent an
//! instruction puts counters on, however many and of however many kinds.
//! [`Trigger::whose`] is who puts them. The object is the permanent, the
//! player its controller and the amount the number of counters put. Sharktocrab's and Emperor of Bones's
//! ([`Trigger::counters_put`]).
//!
//! # `Cycles`
//!
//! "When you cycle [subject]" and "whenever [whose] cycles [subject]" ([CR 702.29c]):
//! "'When you cycle this card' means 'When you discard this card to pay an activation cost
//! of a cycling ability.' These abilities trigger from whatever zone the card winds up in
//! after it's cycled." Typecycling and landcycling are cycling. The subject is the cycled
//! card ([`Subject::This`], or [`Subject::Another`] for "another card"), the player the
//! cycler, the object the card as it now is and the amount the X paid in the cycling cost
//! ([`crate::Amount::X`]). Shark Typhoon's and Decree of Justice's
//! ([`crate::Ability::when_cycled`]), and Lightning Rift's ([`Trigger::cycles`]).
//!
//! # `Acts`
//!
//! "Whenever [whose] [act]" for any act of the set ([`Act`]): a player scries, surveils
//! or searches their library; a creature crews, saddles or explores; a Vehicle or
//! Mount becomes crewed or saddled; day becomes night or night becomes day. A scry or surveil triggers
//! it once the whole process is done ([CR 701.22d]): "An ability that triggers whenever a
//! player scries triggers after the process described in rule 701.22a is complete, even
//! if some or all of those actions were impossible." The player is the one who acts (for
//! day and night, the active player). The subject is [`Subject::A`] of
//! [`Filter::Any`] for a player's act. Archivist of Oghma's, Dimir Spybug's.
//!
//! # `Expends`
//!
//! "Whenever [whose] expend N" ([CR 700.14]): "A player expends N if they pay a cost to
//! cast a spell and the amount of mana that player spent this turn to cast spells prior
//! to paying that cost was less than N and became at least N after paying that cost."
//! N is 1 or more (the card check refuses 0). The player is the one who spent the mana;
//! the subject is [`Subject::A`] of [`Filter::Any`]. Bark-Knuckle Boxer's and Junkblade
//! Bruiser's "whenever you expend 4".
//!
//! [CR 104.2a]: https://yawgatog.com/resources/magic-rules/#R1042a
//! [CR 104.3]: https://yawgatog.com/resources/magic-rules/#R1043
//! [CR 104.3a]: https://yawgatog.com/resources/magic-rules/#R1043a
//! [CR 115.1a]: https://yawgatog.com/resources/magic-rules/#R1151a
//! [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
//! [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
//! [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
//! [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
//! [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
//! [CR 509.3a]: https://yawgatog.com/resources/magic-rules/#R5093a
//! [CR 509.3b]: https://yawgatog.com/resources/magic-rules/#R5093b
//! [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
//! [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
//! [CR 509.3g]: https://yawgatog.com/resources/magic-rules/#R5093g
//! [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
//! [CR 603.2g]: https://yawgatog.com/resources/magic-rules/#R6032g
//! [CR 603.3]: https://yawgatog.com/resources/magic-rules/#R6033
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//! [CR 603.8]: https://yawgatog.com/resources/magic-rules/#R6038
//! [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
//! [CR 700.13]: https://yawgatog.com/resources/magic-rules/#R70013
//! [CR 700.14]: https://yawgatog.com/resources/magic-rules/#R70014
//! [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
//! [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
//! [CR 701.22d]: https://yawgatog.com/resources/magic-rules/#R70122d
//! [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
//! [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a

// The names that the sections link to.
#[cfg(doc)]
use super::{Act, DamageTaker, DealtTo, Declared, PlayKind, Subject, Trigger, TriggerEvent};
#[cfg(doc)]
use crate::effect::{Objects, Players};
#[cfg(doc)]
use crate::filter::Filter;
#[cfg(doc)]
use crate::ids::ZoneSet;
