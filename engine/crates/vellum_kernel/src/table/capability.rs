//! [`Capability`]: what a game's cards may make the stores keep.
//!
//! Implements: none. Records which game mechanics the current card pool can use.

#[cfg(doc)]
use crate::static_ability::Inputs;
#[cfg(doc)]
use vellum_card::{Amount, Condition, Draws, Effect, Modification, Objects};
mod body;
mod face;
mod facts;
pub(in crate::table) use facts::{entered_filters, history_filters, tallies_read};
mod game;
mod given_costs;
mod keywords;
#[macro_use]
mod kinds;
#[macro_use]
mod more_kinds;
mod rule_facts;
use game::mana_change_capabilities;
pub(in crate::table) use game::{
    between_actions, bottoms_spells, damage_as_counters, granted_trigger, life_gain_rules,
    merged_listen_away, ordered_replacements, target_prices,
};
mod set;
mod targets;
mod turn_facts;
pub use set::Capabilities;
pub(in crate::table) use turn_facts::counted_casts;
with_first_capabilities! {
    /// An instruction asks whether its source's power just became some number
    /// ([`Condition::PowerBecameThisWay`]), so the instruction before keeps what it was.
    AsksPowerBefore = 255,
    /// An Aura makes what it enchants a copy of the permanent chosen as it entered
    /// ([`vellum_card::Modification::CopyEntryChoice`]), so each recompute of the layers first
    /// starts and ends those copy effects ([`crate::State::settle_entry_copies`]).
    CopiesEntryChoice = 256,
    /// A permanent may have the full text of the top card of a graveyard
    /// ([`vellum_card::Modification::FullTextOfGraveyardTop`]), so each recompute of the layers
    /// starts and ends those effects once it knows who controls the permanent
    /// ([`crate::State::settle_full_texts`]). Such a game has [`Capability::CopiesEntryChoice`] too,
    /// whose test the refresh already makes.
    TakesFullText = 438,
    /// A change to what spells cost asks if the spell is kicked ([`vellum_card::Filter::WasKicked`]), so a
    /// spell's cost is determined with the kicker its caster announces.
    PricesKicked = 257,
    /// A card reads the colors of mana spent on any spell, not only its own, as Void Mirror
    /// does, so each cast records them.
    ColorsSpentOnAnySpell = 258,
    /// An effect has permanents enter as copies of one it names
    /// ([`vellum_card::Rewrite::EnterAsCopyOf`]). That permanent keeps its last-known information
    /// if it leaves, and whatever enters may ask what the copied card asks.
    CopiesToEnter = 259,
    /// An ability triggers on excess combat damage ([`vellum_card::TriggerEvent::DealtExcessDamage`]),
    /// so a step reads what each permanent lasts before its damage.
    ExcessInCombat = 260,
    /// The game has both a card that enters as a copy and one that reads the mana spent to
    /// cast it. The copier's own face need not read it, as Clone's doesn't, so a spell that
    /// enters as a copy records what was spent on it and carries that to its permanent.
    CopiesReadManaSpent = 261,
    /// As [`Capability::CopiesReadManaSpent`], where a card asks which colors were spent
    /// ([`Condition::SpentMana`]), so such a spell records the mana of each color too.
    CopiesReadColorSpent = 262,
    /// A permanent gives an emblem as it enters that speaks of the cards exiled with it
    /// ([`crate::Memo::EmblemOf`]), so playing cards from exile looks at the emblems.
    LinksEmblems = 263,
    /// A permanent's permission to cast a spell from a graveyard once each turn for its own costs has
    /// that spell exiled afterwards or its permanent enter with a counter
    /// ([`vellum_card::Ability::marks_graveyard_cast`]), so the cast uses the permission as it begins.
    MarksGraveyardCasts = 264,
    /// An ability triggers as its controller becomes a target
    /// ([`vellum_card::TriggerEvent::YouBecomeTargetOfSpellOrAbility`],
    /// [`vellum_card::TriggerEvent::YouBecomeTargetOfSpell`]), so the targets that are players are
    /// matched as well as the objects ([`crate::event::MatchedEvent::PlayerTargeted`]).
    WatchesPlayersTargeted = 265,
    /// A condition asks which objects attacked or blocked this combat.
    CombatDeclarations = 266,
    /// A face lets its owner cast it from exile, so priority considers cards there even when
    /// no other effect gives permission to cast them.
    CastsSelfFromExile = 267,
    /// A batched entry trigger puts that many counters on its source.
    CountsEntrants = 268,
    /// A spell asks whether its controller cast another with its name this game
    /// ([`Condition::CastAnotherOfThisName`]), so the Trackers store counts each player's casts
    /// of that name ([`crate::State::note_named_cast`]).
    NamedCastsThisGame = 269,
    /// A card has two faces that are lands, as a modal double-faced card may
    /// (see [CR 712.9](https://yawgatog.com/resources/magic-rules/#R7129)), so whoever plays it as a
    /// land chooses the face.
    TwoLandFaces = 270,
    /// A card names creatures blocked earlier this combat, even after the block ends.
    ReadsEarlierBlocks = 271,
    /// A delayed ability asks what the creature it carries dealt damage to
    /// ([`vellum_card::Filter::DEALT_DAMAGE_BY_CARRIED`]), so a permanent also remembers a source
    /// that had left the battlefield before it dealt the damage ([`crate::Memo::DamagedBy`]).
    DamagedByCarried = 272,
    /// A cost, or a permanent as it enters, puts cards from exile into their owners' graveyards
    /// ([`vellum_card::CostPart::process`], [`vellum_card::EntryAction::Process`]), so cards exiled face down together remember that they were (see CR 406.4).
    ProcessesExiled = 273,
    /// A permanent can offer to reveal its controller's first draw each turn.
    RevealFirstDraw = 274,
    /// A spell cost counts other cards in the caster's graveyard.
    PricesByGraveyard = 275,
    /// A throw can land on tokens. Each token needs its own cell on the mat.
    ThrowsOntoTokens = 276,
    /// A card asks whether a permanent dealt combat damage to a creature this turn
    /// ([`Condition::DealtCombatDamageToCreatureThisTurn`]), so each that does is marked
    /// ([`crate::Memo::CombatDamagedCreature`]).
    CombatDamagedCreature = 277,
    /// An ability triggers on a sacrifice made while casting a spell
    /// ([`vellum_card::TriggerEvent::SacrificedWhileCasting`]), so the state says that a spell is
    /// being cast even when its caster is asked nothing.
    WatchesCastSacrifices = 278,
    /// A change to what spells cost asks for the spell's power ([`vellum_card::Filter::asks_power`]),
    /// so a spell's cost is determined with the power it has on the stack
    /// ([`crate::State::spell_power_toughness`]).
    PricesPower = 279,
    /// An ability that triggers on combat damage says "defending player"
    /// ([`vellum_card::Ability::names_defender_of_damage`]), so it carries the player its creature
    /// attacks in place of the player dealt the damage.
    NamesDefenderOfDamage = 280,
    /// An ability triggers on a player activating a mana ability of a permanent, or of any source
    /// with a chosen name ([`vellum_card::Act::ActivatesMana`],
    /// [`vellum_card::Act::ActivatesWithoutTap`]), so each such activation is matched against the
    /// game's act triggers. Or a card counts the lands a player tapped for mana this turn
    /// ([`vellum_card::Tally::LandsTappedForMana`]).
    WatchesManaActivations = 281,
    /// An ability restricts which mana can pay for its {X} symbols, or for its whole cost
    /// ([`vellum_card::Ability::spends_only_mana_of_chosen_color`]).
    SpendOnlyOnX = 282,
    /// A card asks how much damage it dealt this turn to anything
    /// ([`vellum_card::Amount::DamageBySourceThisTurn`]), so all damage dealt is added up for its
    /// source ([`crate::State::note_damage_by`]).
    DamageBySource = 283,
    /// A card has cipher ([`vellum_card::KeywordEffect::Cipher`]), so layer 6 looks for
    /// cards in exile that are encoded on a permanent and grants it cipher's triggered ability for
    /// each ([`crate::Memo::EncodedOn`]).
    HasCipher = 284,
    /// An ability that triggers as its permanent enters carries the counters on it
    /// ([`vellum_card::TriggerEvent::EntersCounting`]), which are counted again as the ability is
    /// put on the stack.
    CountsCountersEntered = 285,
    /// An ability of a token names the permanent that created the token
    /// ([`vellum_card::Objects::Creator`]), so creating one records that permanent
    /// ([`crate::Memo::CreatedBy`]).
    NamesCreator = 286,
    /// A card asks which spell of the turn a spell on the stack was
    /// ([`vellum_card::Filter::SpellCastOrdinalThisTurn`]), so each spell remembers it as it is cast
    /// ([`crate::Memo::CastOrdinal`]).
    RemembersCastOrdinal = 287,
    /// A card in a graveyard has permanents enter with counters
    /// ([`crate::elsewhere::enters_with_counters`]), so each permanent that enters looks for one
    /// there.
    GraveyardEntersCounters = 288,
    /// A change to what spells cost asks whether a spell shares a card type with the cards exiled
    /// with the permanent that makes it ([`vellum_card::Filter::shares_card_type_with`]), so the
    /// cost calculation asks each such permanent.
    PricesByLinkedExile = 289,
    /// A card asks how many creatures dealt a player damage this turn (`vellum_card`'s
    /// `Tally::DistinctCreaturesDealtDamageTo`), so each source of damage to a player is noted with
    /// whether it was a creature as it dealt the damage
    /// ([`crate::State::note_damage_to_player`]).
    CountsCreatureDealers = 290,
    /// A card reads what a permanent devoured ([`vellum_card::Amount::Devoured`],
    /// [`vellum_card::Amount::DevouredMatching`]), so each permanent that devours remembers the
    /// number, whatever its own face says, since it may become a copy of that card.
    ReadsDevoured = 291,
    /// A player may get an emblem that prevents all but some of the damage a source would deal
    /// ([`crate::static_ability::limits_damage`]), so damage is matched against the emblems too.
    EmblemLimitsDamage = 292,
    /// A player may pay to stop a delayed triggered ability from triggering
    /// ([`vellum_card::Trigger::cancelable_by`]), so each priority looks for one they can pay for.
    CancelableDelayed = 293,
    /// A card has a forecast ability ([`vellum_card::Ability::is_forecast`]), so its owner's upkeep
    /// is a stop while they can activate it.
    Forecasts = 419,
    /// A mana ability chooses objects to pay its cost ([`crate::table::outlet_part`]).
    /// Other priced mana abilities need no scan for these choices.
    ManaOutlet = 294,
    /// An effect lets a player play the cards of an opponent's hand
    /// ([`vellum_card::Governed::PlayFromHandOf`]), so priority offers those too.
    PlaysFromTheirHand = 295,
    /// A filter asks for "defending player's" objects ([`vellum_card::Filter::reads_defending_player`]),
    /// so choosing targets and activating an ability look for one that does.
    ReadsDefendingPlayer = 297,
    /// An ability that triggers as its own permanent enters counts the times that was kicked or its
    /// squad cost was paid ([`vellum_card::Ability::counts_kicks_as_it_enters`]), so an enters
    /// ability keeps that number as it triggers.
    EntersCountingKicks = 296,
    /// A card asks whether an object has the same name as a spell that was cast this turn
    /// ([`vellum_card::Filter::SameNameAsSpellCastThisTurn`],
    /// [`vellum_card::Condition::PlayerCastSameNameThisTurn`]), so the names of each spell are noted
    /// as it is cast ([`crate::State::note_spell_names`]).
    TracksSpellNamesCastThisTurn = 298,
    /// A filter asks for a name in common with a card exiled with its source
    /// ([`vellum_card::Filter::SameNameAs`] of [`vellum_card::Objects::ExiledWithThis`]), so the
    /// matcher of an entering permanent looks for one that does.
    NamesExiledCards = 299,
    /// A card asks whether a permanent entered since a player's last turn ended
    /// ([`vellum_card::Filter::EnteredSinceYourLastTurnEnded`]), so each permanent that enters remembers
    /// who has ended no turn since ([`crate::Memo::EnteredSinceTurnOf`]).
    ReadsEntriesSinceTurn = 300,
    /// An effect takes protection from some colors from a permanent and leaves it the rest
    /// ([`Modification::LoseProtectionFrom`](vellum_card::Modification::LoseProtectionFrom)), so a
    /// protection from colors that a row or a face gives asks which of them were lost since.
    LosesProtectionFromColors = 301,
    /// A card asks whether a creature attacked or blocked since your last upkeep
    /// ([`vellum_card::Filter::AttackedOrBlockedSinceYourLastUpkeep`]), so each declared attacker
    /// and blocker records it until each player's upkeep ends.
    AttackedOrBlockedSinceUpkeep = 302,
    /// A card has haunt ([`vellum_card::KeywordEffect::Haunt`]), so spell resolution and leaving
    /// permanents check for it.
    Haunts = 303,
    /// A card triggers when a permanent is destroyed by a spell or ability an opponent
    /// controls.
    DestroyedByOpponent = 304,
    /// A card has a state trigger watching whether another permanent matches a condition.
    PermanentStateTrigger = 305,
    /// A card checks whether a permanent came under its current controller's control
    /// this turn.
    ReadsControlTurn = 306,
    /// A card has epic ([`vellum_card::Ability::epic`]), so each spell that resolves looks for it
    /// (see CR 702.50a).
    Epic = 307,
    /// A card has a player reveal each card they draw, or triggers on a card with a chosen name
    /// being drawn, so each draw is looked at as it is made.
    WatchesDraws = 308,
    /// A static ability changes the color words of every spell and permanent
    /// ([`vellum_card::Modification::ReadColorWordsAsChosen`]), so each recompute of the layers
    /// first starts and ends those changes ([`crate::State::settle_words_of_all`]).
    ChangesWordsOfAll = 309,
    /// A filter asks for the name of a card spliced onto a spell
    /// ([`vellum_card::Filter::SameNameAsSplicedOnto`]), so a resolution keeps the cards spliced
    /// onto a target as it moves that spell.
    ReadsSplicedCards = 310,
    /// A card has or grants an ability that may put its permanent on top of its owner's library
    /// rather than into a graveyard ([`vellum_card::Rewrite::MayToLibraryTop`]).
    MayDieOntoLibrary = 311,
    /// A card names the creatures that were in a block with a creature this turn
    /// ([`vellum_card::Objects::BlockedOrWasBlockedByThisTurn`]), so both creatures of each block
    /// remember the other until the turn ends ([`crate::Memo::InBlockThisTurnWith`]).
    ReadsBlocksThisTurn = 312,
    /// A card has an activated ability that works while it is a spell on the stack, so priority looks
    /// for one among the spells there.
    ActivatesOnStack = 313,
    /// A card has an ability its owner may use any time they could mulligan
    /// ([`vellum_card::Ability::any_time_you_could_mulligan`]), so each mulligan declaration looks
    /// for one in the player's hand.
    ActsInsteadOfMulligan = 314,
    /// A card in a graveyard is counted as one with another name by the effects of some spells
    /// ([`vellum_card::Governed::CountedAsNamedBySpell`]), so an effect that looks for a name asks
    /// each card there.
    CountsAsNamed = 316,
    /// An effect makes a delayed ability for each permanent that counters were just distributed to
    /// ([`vellum_card::KeywordEffect::DelayForCountersPut`]), so a distribution keeps how many each
    /// got.
    NotesCountersPut = 315,
    /// A card asks whether a player had no cards in hand as the turn began
    /// ([`crate::trackers::TurnFlag::BeganEmptyHanded`]).
    BeganEmptyHanded = 317,
    /// A card asks whether a player was the monarch as the turn began
    /// ([`crate::trackers::TurnFlag::BeganAsMonarch`]).
    BeganAsMonarch = 376,
    /// A card asks what a player's life total was as the turn began
    /// ([`vellum_card::Amount::LifeAsTurnBegan`]), so each turn records it.
    BeganLife = 395,
    /// A card asks how many untapped lands a player controlled as the turn began
    /// ([`vellum_card::Amount::UntappedLandsAsTurnBegan`]), so each turn counts them.
    BeganUntappedLands = 394,
    /// Each player secretly chooses a number
    /// ([`vellum_card::ChoiceEffect::asks_secret_numbers`]), or one player does and an opponent
    /// guesses it ([`vellum_card::ChoiceEffect::GuessUnused`]), so a state dealt for one
    /// player draws the others' numbers anew ([`crate::observation::Observation::determinize`]).
    SecretNumbers = 318,
    /// A delayed ability lasts "for as long as any of those cards remain exiled"
    /// ([`vellum_card::Duration::WhileAnyCarriedExiled`]), so the beginning of each step ends those
    /// that carry no card still in exile. Or it lasts "for as long as [its source] remains tapped"
    /// ([`vellum_card::Duration::WhileSource`]), which the state-based checks end too.
    DelaysWhileExiled = 319,
    /// An ability triggers as any spell or ability is put onto the stack
    /// ([`vellum_card::TriggerEvent::PutOntoStack`]) or has targets chosen
    /// ([`vellum_card::TriggerEvent::ChoosesTargets`]), so each is matched once its targets are chosen
    /// ([`crate::event::MatchedEvent::PutOntoStack`], [`crate::event::MatchedEvent::TargetsChosen`]).
    WatchesStack = 320,
    /// A face, token or ability can give a permanent storied (see CR 702.195a), so a player who
    /// controls three or more permanents that are artifacts, Sagas or legendary gets an enduring
    /// story.
    Storied = 321,
    /// A static ability changes what spells cost from the command zone as well as from the
    /// battlefield ([`vellum_card::Ability::eminence`]), so a cost is asked of the cards there.
    Eminence = 322,
    /// An ability names what another ability of its object assimilated
    /// ([`vellum_card::Objects::AssimilatedWithThis`]), so assimilating a permanent records that
    /// object ([`crate::Memo::AssimilatedWith`]).
    NamesAssimilated = 331,
    /// An ability triggers as a creature is tapped to pay a teamwork cost
    /// ([`vellum_card::Act::TapsForTeamwork`]), so the player who pays one may tap more creatures
    /// than the power it asks.
    WatchesTeamwork = 332,
    /// A card lets each player play the cards that they exiled with it this turn
    /// ([`vellum_card::Governed::PlayOwnExiledThisTurn`]), so each card exiled by an instruction that
    /// links it to its source remembers who exiled it ([`crate::Memo::ExiledThisTurnBy`]).
    ReadsExiledThisTurn = 333,
    /// An effect lasts "until your next upkeep"
    /// ([`vellum_card::Duration::UntilYourNextUpkeep`]), so the beginning of every upkeep ends
    /// the active player's, or "until the end of your next upkeep"
    /// ([`vellum_card::Duration::UntilEndOfYourNextUpkeep`]), which that upkeep's end does.
    UntilYourNextUpkeep = 334,
    /// A card gives a player rad counters, so the table holds the triggered ability they cause
    /// ([`vellum_card::designations::RADIATION`]), which is matched as the active player's
    /// where those of the designations are ([`Capability::PlayerMarks`]).
    Radiation = 335,
    /// A face, token or ability can give a permanent space sculptor (see CR 702.158a), so the
    /// state-based actions assign creatures to sectors.
    Sectors = 337,
    /// A card puts hone counters on permanents ([`vellum_card::CounterKind::Hone`]), so layer 7c
    /// adds the power that the ones on each Equipment give the creature it is attached to (see
    /// CR 122.1j).
    HoneCounters = 338,
    /// A card asks whether a player has begun an extra turn this game
    /// ([`Condition::BegunExtraTurnThisGame`]), so each extra turn that begins is noted for the player
    /// who takes it ([`crate::turn::begun`]).
    BegunExtraTurn = 339,
    /// An ability asks as it resolves which costs were paid for its source's spell
    /// ([`vellum_card::Condition::Paid`]) or who controls its source, so the last-known row keeps
    /// both if the source leaves while the ability waits ([`crate::state::LastKnown::paid`]).
    ReadsDepartedCosts = 340,
    /// Damage dealt to a permanent may heal it of the damage marked before
    /// ([`vellum_card::Rewrite::DealAndClearPriorDamage`]).
    HealsPriorDamage = 341,
    /// A card asks whether a player scried this turn ([`crate::trackers::TurnFlag::Scried`]).
    Scried = 342,
    /// A card asks whether a permanent has dealt combat damage
    /// ([`vellum_card::Filter::HasDealtCombatDamage`]), so its source remembers it
    /// ([`crate::Memo::DealtCombatDamage`]).
    ReadsDealtCombatDamage = 343,
    /// A card asks which creatures crewed its source this turn, and not which saddled it
    /// ([`vellum_card::Filter::CrewedThisThisTurn`]), so each creature tapped for a crew cost
    /// remembers the Vehicle ([`crate::Memo::Crewed`]).
    ReadsCrewOfThis = 344,
    /// A card counts how many times a player has cast their commanders
    /// ([`vellum_card::Amount::CommanderCasts`]), so each cast of one from the command zone marks
    /// the layer results stale ([`State::count_commander_cast`](crate::State::count_commander_cast)).
    CountsCommanderCasts = 345,
    /// A commander pays its tax with life
    /// ([`vellum_card::Ability::commander_tax_paid_in_life`]).
    CommanderTaxInLife = 404,
    /// A card asks whom its source attacked in the last combat ([`crate::Memo::RecentAttacks`]).
    RemembersCombats = 346,
    /// A card gives spells sunburst ([`crate::GameTable::remembers_colors_spent`]).
    GrantsSunburst = 347,
    /// A face has the supertype world, so the state-based actions carry out the world rule (see
    /// CR 704.5k) and permanents remember who got the supertype first ([`crate::Memo::WorldRank`]).
    WorldRule = 348,
    /// A batched "one or more cards leave a graveyard" ability names what left
    /// ([`vellum_card::ChoiceEffect::MayCopyCardThatLeft`]), so the trigger carries the printed
    /// card of each matching card that left ([`crate::State::carry_printed_cards`]).
    CarriesCardsThatLeftGraveyard = 349,
    /// A card asks whether a permanent dealt damage to another creature this turn
    /// ([`Condition::DamagedAnotherCreatureThisTurn`]), so each that does is marked
    /// ([`crate::Memo::DamagedAnotherCreature`]).
    DamagedAnotherCreature = 350,
    /// A rule change lets a player cast a spell by paying life equal to its mana value
    /// rather than its mana cost ([`vellum_card::Governed::LifeForManaValueOnce`]).
    LifeForManaValue = 352,
    /// Players secretly vote, or secretly choose one of two words or of a few numbers
    /// ([`vellum_card::ChoiceEffect::asks_in_secret`]), so a state dealt for one player draws the
    /// others' answers anew ([`crate::observation::Observation::determinize`]).
    SecretVotes = 353,
    /// A card asks which cards in a graveyard a player surveilled there this turn
    /// ([`vellum_card::GraveArrival::Surveilled`]), so surveiling records the cards that reach a
    /// graveyard ([`crate::Memo::SurveilledBy`]).
    ReadsSurveilledGraveyard = 354,
    /// A card exiles a card linked to a creature and grants it a combat-damage copy-and-cast
    /// trigger ([`vellum_card::KeywordEffect::ExileAndGrantCombatCast`]), so layer 6 looks for
    /// [`crate::Memo::ExiledCombatCast`] links.
    ExilesLinkedGrant = 355,
    /// A change to what spells cost asks whether the caster owns the spell
    /// ([`vellum_card::Filter::asks_if_owned`]), so a spell's cost is determined with its owner
    /// read from the object being cast.
    PricesOwner = 356,
    /// A face has paradigm ([`vellum_card::Ability::paradigm`]), so successful spell resolutions
    /// record the controller and spell name ([`crate::State::note_spell_resolved`]).
    Paradigm = 357,
    /// A card reads how much damage a permanent was dealt this turn by sources a player
    /// controlled ([`Amount::DamageTakenFromThisTurn`]), so damage to permanents records
    /// [`crate::effects::damage_sources::TurnFact::DamageTakenFrom`].
    DamageTakenFrom = 358,
    /// An enters trigger asks whether this particular ability put the entering permanent onto the
    /// battlefield ([`Condition::EnteredWithThisAbility`]), so putting permanents onto the
    /// battlefield records [`crate::effects::damage_sources::TurnFact::EnteredWithAbility`].
    ChecksEnteredWithAbility = 359,
    /// A card asks how many cards were in a player's starting deck
    /// ([`Condition::StartingDeckAtLeast`]), so a restarted game and a subgame record how many each
    /// player begins with ([`crate::State::record_starting_decks`]).
    ReadsStartingDeck = 360,
    /// A card asks whether an attacker enlisted a creature this combat
    /// ([`vellum_card::Filter::EnlistedThisCombat`]), so paying an enlist cost records
    /// [`crate::effects::damage_sources::TurnFact::Enlisted`].
    EnlistedThisCombat = 361,
    /// An effect lasts "this turn and next turn" ([`vellum_card::Duration::EndOfNextTurn`]), so the
    /// beginning of every turn has those that waited for it end with it.
    EndsWithNextTurn = 365,
    /// An effect lasts "until end of combat on your next turn"
    /// ([`vellum_card::Duration::ThroughNextCombat`]), so the beginning of every turn has the active
    /// player's end with that turn's combat phase, and both that phase and the cleanup step end them.
    EndsWithNextTurnsCombat = 433,
    /// An effect lasts "until its controller's next untap step"
    /// ([`vellum_card::Duration::UntilTheirNextUntapStep`]), so the beginning of every untap step
    /// ends the active player's.
    UntilNextUntapStep = 363,
    /// A card has a static ability that works only while it is a spell and changes permanents, as
    /// "as long as this is on the stack, each creature has ..." does
    /// ([`crate::elsewhere::on_the_stack_of_permanents`]), so the layers list those of the spells on
    /// the stack, whose moves mark the layer results stale.
    SpellStatics = 364,
    /// A card asks which cards in a graveyard were milled this turn
    /// ([`vellum_card::GraveArrival::Milled`]), so milling records the cards that reach a graveyard
    /// ([`crate::Memo::MilledThisTurn`]).
    ReadsMilledGraveyard = 366,
    /// The counters on some card stay on it as it changes zones
    /// ([`vellum_card::Ability::retain_counters_except`]), so each move looks for that ability, and
    /// the counters on a card off the battlefield are read with its characteristics.
    KeepsCounters = 372,
    /// A card reads the toughness of the creature sacrificed for a spell's emerge cost
    /// ([`vellum_card::PaidAmount::EmergeToughness`]), so paying that cost writes
    /// [`crate::Memo::EmergeToughness`] and the permanent the spell becomes keeps it.
    ReadsEmergeToughness = 370,
    /// A card compares creature types with the creatures that convoked its spell
    /// ([`vellum_card::Objects::Convoked`]), so one that leaves the battlefield before the spell
    /// resolves is read as it last was, through [`crate::Memo::ConvokerLeft`].
    ReadsDepartedConvokers = 371,
    /// An ability triggers on damage to a player being prevented
    /// ([`vellum_card::TriggerEvent::DamagePreventedTo`]), so what is prevented of the damage dealt
    /// to each player at one time is added up.
    DamagePrevented = 367,
    /// An ability triggers whenever players finish voting
    /// ([`vellum_card::TriggerEvent::VotingFinished`]), so the end of each ballot records who
    /// voted alike ([`crate::State::carry_votes`]).
    WatchesVotes = 373,
    /// A spell's cost takes half of its caster's permanents of a kind, rounded up
    /// ([`vellum_card::Measure::HalfUp`]), so casting a spell counts them.
    CostsHalf = 374,
    /// An ability finds the tokens created with its source ([`vellum_card::Filter::CreatedWithThis`]),
    /// so creating a token links it to the object whose ability creates it
    /// ([`crate::Memo::PutOntoBattlefieldWith`]).
    LinksCreatedTokens = 375,
    /// A card reads the greatest damage that one source dealt one permanent or player this turn
    /// ([`Amount::GreatestDamageThisTurn`]), so dealing damage notes it
    /// ([`crate::State::note_greatest_damage`]).
    GreatestDamage = 377,
    /// A card asks which creatures a creature blocked this turn, or who controlled one then
    /// ([`vellum_card::Objects::BlockedThisTurnBy`],
    /// [`vellum_card::Players::ControllerWhenBlockedBy`],
    /// [`vellum_card::TargetSpec::blocked_this_turn_by_target`]), so each block records
    /// [`crate::effects::damage_sources::TurnFact::Blocked`].
    ReadsWhatBlocked = 379,
    /// A card asks which creatures could have attacked this turn
    /// ([`vellum_card::Filter::CouldHaveAttackedThisTurn`]), so each declare attackers step begins by
    /// recording [`crate::effects::damage_sources::TurnFact::CouldAttack`].
    ReadsPossibleAttackers = 378,
    /// A permanent does something as it becomes attached
    /// ([`vellum_card::Replaced::ThisAttaches`]), so an instruction that attaches one reads its
    /// abilities and may ask a player something.
    ActsAsAttached = 380,
    /// A card asks whether a permanent turned face up this turn
    /// ([`vellum_card::Filter::TurnedUpThisTurn`]), so turning one face up records
    /// [`crate::effects::damage_sources::TurnFact::TurnedUp`].
    TurnedUpThisTurn = 381,
    /// A card counts the players attacked this combat ([`Amount::PlayersAttacked`]), so a trigger
    /// on one creature's attack records how many there are where its ability asks.
    CountsPlayersAttacked = 382,
    /// A card counts the creatures tapped to pay for one crew ability ([`PaidAmount::CrewPaymentCount`]),
    /// so the ability keeps their number where it would keep X, and its Vehicle's trigger on becoming
    /// crewed records it.
    CountsCrewPayment = 431,
    /// A card asks whether a creature had to attack
    /// ([`vellum_card::Condition::HadToAttackThisCombat`]), so each attacker with a requirement to
    /// attack records [`crate::effects::damage_sources::TurnFact::HadToAttack`].
    ReadsForcedAttacks = 432,
    /// A permanent's power is the greatest mana value it noted this turn
    /// ([`Amount::GreatestExiledThisTurn`]), so each card put into exile is noted for it
    /// ([`crate::State::note_exiled_mana_value`]).
    NotesExiled = 328,
    /// A card asks whom a player attacked this turn with a creature of a kind
    /// ([`Condition::AttackedPlayerThisTurnWith`]), so the declaration of attackers notes it
    /// ([`crate::State::note_attacked_with`]).
    AttackedPlayersWith = 329,
    /// An effect lasts "until a player casts a creature spell"
    /// ([`vellum_card::Duration::UntilPlayerCasts`]), so each spell that becomes cast ends those
    /// that wait for one like it ([`crate::State::end_until_player_casts`]).
    UntilPlayerCasts = 324,
    /// An effect lasts "until end of turn, or until any player rolls a 1"
    /// ([`vellum_card::Duration::EndOfTurnOrRolled`]), so each die rolled ends those that wait for its
    /// result ([`crate::State::end_until_rolled`]), and so does the cleanup step.
    UntilDieRolled = 426,
    /// A card asks which permanents its source phased out
    /// ([`vellum_card::Filter::PhasedOutWithThis`]), so each remembers what did
    /// ([`crate::Memo::PhasedOutWith`]).
    ReadsPhasedOutWith = 425,
    /// A permanent phases out until a player rolls low while visiting Attractions
    /// ([`vellum_card::KeywordEffect::PhaseOutUntilVisitRoll`]), so each such roll looks for what
    /// waits for it ([`crate::State::phased_out_until_roll`]).
    PhasesOutUntilRoll = 410,
    /// An effect lasts "for as long as that card remains on top of your library"
    /// ([`vellum_card::Duration::WhileTopOfLibrary`]), so the rules end it once the card is not on
    /// top ([`crate::State::end_off_top`]) and in the cleanup step.
    FollowsTopCard = 325,
    /// A cast trigger counts the objects and players its subject asks the spell to target
    /// ([`vellum_card::Trigger::counted_targets`]), so the number is found as the ability triggers.
    CountsSpellTargets = 391,
    /// A card grants an ability that has its permanent enter with counters, as granted modular
    /// does ([`crate::listener::enters_with_fixed_counters`]), so the grants an entering permanent
    /// would have are read for them.
    GrantsEntryCounters = 392,
    /// A permanent changes the number of counters put on itself
    /// ([`vellum_card::Replacement::is_of_its_own_counters`]), so an entering permanent's own
    /// abilities are read for the counters it enters with.
    ReplacesOwnCounters = 411,
    /// Exercises the seventh word of [`Capabilities`] in kernel tests.
    #[cfg(test)]
    TestSeventhWord = 384,
    /// A card asks what its source has dealt damage to this game ([`vellum_card::PlayerDamage::ByThis`],
    /// [`vellum_card::Filter::DealtDamageByThis`]), so each source and planeswalker remembers it
    /// ([`crate::Memo::DamagedPlayers`], [`crate::Memo::DamagedThisGameBy`]).
    ReadsDamagedThisGame = 386,
    /// A card asks how often a permanent regenerated this turn
    /// ([`Amount::TimesRegeneratedThisTurn`]), so each regeneration records
    /// [`crate::effects::damage_sources::TurnFact::Regenerated`].
    CountsRegenerations = 387,
    /// A card asks whether a creature was blocked this turn
    /// ([`vellum_card::Filter::WasBlockedThisTurn`]), so each that becomes blocked records
    /// [`crate::effects::damage_sources::TurnFact::WasBlocked`].
    ReadsBecameBlocked = 326,
    /// A card asks whether a creature blocked or became blocked since a player's last upkeep
    /// ([`vellum_card::Filter::BlockedOrBecameBlockedSinceYourLastUpkeep`]), so each creature that
    /// does either records it until each player's upkeep ends ([`crate::Memo::InBlockSinceUpkeep`]).
    InBlockSinceUpkeep = 437,
    /// A card asks which permanents were tapped this turn to pay for its source's abilities
    /// ([`vellum_card::Filter::TappedToPayForThis`]), so each permanent tapped for the cost of an
    /// activated ability remembers that ability's source ([`crate::Memo::TappedToPayFor`]).
    ReadsTappedToPay = 429,
    /// A card asks whether a permanent attacked during a player's last turn
    /// ([`vellum_card::Filter::AttackedDuringYourLastTurn`]), so each attacker remembers the turn
    /// ([`crate::Memo::TurnsAttacked`]).
    RemembersLastTurnsAttackers = 327,
    /// A card asks which creatures dealt its source damage this turn
    /// ([`vellum_card::Filter::DealtDamageToThisThisTurn`]), so damage to a permanent records
    /// [`crate::effects::damage_sources::TurnFact::Damaged`].
    ReadsDamagersOfThis = 388,
    /// A card asks about the spells that dealt a player damage this turn
    /// ([`vellum_card::PlayerDamage::spells`]), so each that does records
    /// [`crate::effects::damage_sources::TurnFact::SpellDamage`].
    ReadsSpellDamage = 385,
    /// An effect stops the creatures that its target deals damage to from being regenerated
    /// ([`vellum_card::RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE`]), so damage dealt to a creature
    /// asks whether one is in force for what dealt it.
    BansRegenerationByDamage = 389,
    /// The effect of a static ability goes on until end of turn after its permanent leaves the
    /// battlefield ([`vellum_card::Ability::lingering`]), so each batch of moves looks for such a
    /// permanent, and the layers look for effects that outlived theirs.
    Lingers = 390,
    /// A card names what was exiled for each player ([`vellum_card::Objects::MovedForPlayer`]),
    /// so a resolution notes whom each card it exiles was exiled for.
    ReadsMovedForPlayer = 393,
    /// A card grants "If this permanent would leave the battlefield, exile it instead"
    /// ([`crate::listener::replaces_own_leaving`]).
    GrantsLeavingExiled = 396,
    /// A card asks which player exiled a card, by a spell or by an ability
    /// ([`crate::Memo::MadeExiledBy`]).
    ReadsWhoExiled = 397,
    /// An effect gives cards in a graveyard flashback for a cost with colored mana
    /// ([`vellum_card::FlashbackCost::Mana`]), so each cast from there looks for one.
    GivesFlashbackForMana = 398,
    /// A creature is destroyed by the damage marked on it only once a single source dealt enough
    /// ([`vellum_card::PermanentRule::LethalDamageFromOneSource`]), so damage marked on a creature
    /// records [`crate::effects::damage_sources::TurnFact::MarkedBy`].
    MarksDamageBySource = 399,
    /// An effect gives an object the abilities of other cards ([`vellum_card::Modification::Lend`]),
    /// so each card an ability exiles remembers which card's ability did so
    /// ([`crate::Memo::ExiledByAbilityOf`]).
    LendsAbilities = 400,
    /// An instruction permits a player to cast the cards exiled with its source
    /// ([`vellum_card::Objects::ExiledWithThis`]), so a card exiled with it later gets the
    /// permission too ([`crate::State::permissions_for_exiled_with`]).
    PermitsExiledLater = 418,
    /// A card triggers when "one or more" creatures fight or become blocked
    /// ([`vellum_card::Trigger::is_of_creatures_together`]), so those that do at one time are matched
    /// together.
    WatchesCreaturesTogether = 442,
    /// A card says the mana value of each permanent an instruction moved off the battlefield
    /// ("gains life equal to its mana value"), so each permanent that leaves keeps a row of what
    /// it was.
    ReadsMovedPermanents = 408,
    /// A card triggers when a permanent is destroyed, whatever destroys it
    /// ([`vellum_card::TriggerEvent::Destroyed`]).
    WatchesDestruction = 443,
    /// An "enters" ability about any player's permanents says "that player", the one who controlled
    /// the permanent as it entered ([`vellum_card::Ability::names_the_entrants_controller`]).
    NamesEntrantsController = 444,
    /// A spell has assist ([`vellum_card::CastingOption::Assist`]) or a rule change gives it to one, so paying for a spell asks
    /// whether another player helps, and what a player can pay for counts that help.
    Assist = 434,
    /// A card triggers on who put a permanent onto the battlefield
    /// ([`vellum_card::TriggerEvent::PutOntoBattlefieldBy`]), so each batch of entries names that
    /// player and notes it ([`crate::State::note_put_onto_battlefield_by`]).
    NotesPutters = 445,
    /// A card asks which abilities on the stack target an object
    /// ([`vellum_card::Filter::TargetedByAbilityOf`]), so a target's reader looks for that question.
    ReadsTargetingAbilities = 435,
    /// A card asks whether one source dealt enough damage while a player controlled it
    /// ([`vellum_card::Condition::OneSourceDealtAtLeast`]), so all damage dealt is added up by its
    /// source and that source's controller ([`crate::State::note_controlled_damage`]).
    DamageByControlledSource = 447,
    /// A card has a player who puts a permanent onto the battlefield sacrifice one for it
    /// ([`vellum_card::Replaced::EntersFor`]), so each batch of entries looks for such an ability and
    /// each instruction ends with what is owed ([`crate::State::take_owed_sacrifices`]).
    OwesSacrifices = 428,
    /// A card asks for the last card a player drew this turn
    /// ([`vellum_card::Filter::LastCardDrawnThisTurn`]), so each card drawn remembers that it is
    /// ([`crate::State::remember_last_drawn`]).
    ReadsLastDrawn = 427,
    /// A card grants a replacement effect about something other than the permanent that gains it
    /// ([`crate::listener::replaces_another_event`]).
    GrantsOtherReplacement = 446,
    /// A card names the permanents that an object put a counter on
    /// ([`vellum_card::Objects::NotedByThisStill`]), so each permanent that got one from such an
    /// object remembers it ([`crate::Memo::CounterPutBy`]).
    LinksCountersPut = 401,
    /// A card names the creatures that died this turn after an object dealt damage to them
    /// ([`vellum_card::Objects::DiedThisTurnDamagedByThis`]), so the card of each remembers what
    /// had ([`crate::Memo::DiedDamagedBy`]).
    NamesDamagedDead = 424,
    /// A permanent can have phasing ([`vellum_card::Keywords::PHASING`]), so each untap step looks
    /// for the active player's permanents that phase out.
    Phasing = 439,
    /// A card asks how many cards are above it in its owner's graveyard
    /// ([`vellum_card::Condition::CardsAboveInGraveyard`]) or which card is directly above it
    /// ([`vellum_card::Condition::CardDirectlyAboveInGraveyard`]), so cards put into graveyards together
    /// are arranged for it ([`crate::State::arrange_for_graveyard`]).
    ArrangesGraveyard = 403,
    /// A permanent sacrifices others as it enters ([`vellum_card::Rewrite::SacrificeAllFirst`]),
    /// so each permanent about to enter is asked whether it does.
    SacrificesNamesakes = 406,
    /// A target filter asks who cast a permanent this turn
    /// ([`vellum_card::Filter::CastThisTurnByYou`]), so each permanent spell notes its caster as it
    /// resolves ([`crate::Memo::CastThisTurn`]).
    NotesCasters = 436,
    /// A card asks how much damage was dealt this turn by the sources a filter accepts
    /// ([`vellum_card::Tally::DamageTakenFrom`], [`vellum_card::Amount::DamageTakenThisTurnFrom`]), so
    /// all damage dealt is asked of each such filter ([`crate::Met::DamageFrom`]).
    AddsUpDamageFrom = 423,
    /// A card names the spells of a kind that a player cast this turn
    /// ([`vellum_card::ChoiceEffect::DealHalfOfSpellsDamage`]), so each such spell is noted as it is
    /// cast ([`crate::State::note_cast_as`]).
    NotesSpellsCast = 422,
    /// A shield prevents the damage that a spell or ability which targets its permanent would cause
    /// ([`vellum_card::Prevention::CausedByTargeting`]), so each resolution says what it targets
    /// ([`crate::State::wake_targeting_shields`]).
    ShieldsReadTargets = 421,
    /// Something is done as each instruction of a resolution ends: a state trigger is matched (see
    /// CR 603.8), a sacrifice is owed ([`Capability::OwesSacrifices`]), or a source that stayed is
    /// forgotten ([`Capability::ReadsSourceStats`]). One test asks for all three.
    AfterInstruction = 420,
    /// An ability asks whether its source is monstrous
    /// ([`vellum_card::Condition::Monstrous`]), so a monstrous source that leaves while its
    /// ability waits or is on the stack keeps its row (see CR 603.4, see CR 608.2h).
    ReadsMonstrous = 416,
    /// An ability asks whether a permanent is renowned ([`vellum_card::Condition::Renowned`]),
    /// other than renown's own "if it isn't renowned", so a renowned permanent keeps that as it
    /// leaves (see CR 608.2h).
    ReadsRenowned = 413,
}
