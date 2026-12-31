//! Turn tallies: how much of something happened this turn, last turn or this game, for each
//! player the tally is kept for.

use super::Comparison;
use crate::counter::CounterKind;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaColor;

/// What a turn tally counts, for each player it is kept for: "the life you gained this turn"
/// (Silversmote Ghoul), "no spells were cast last turn" (Afflicted Deserter), "you descended
/// this turn" (Enterprising Scallywag).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tally {
    /// The spells the player cast.
    SpellsCast,
    /// The cards the player drew.
    CardsDrawn,
    /// The creatures the player declared as attackers.
    AttackersDeclared,
    /// The life the player lost.
    LifeLost,
    /// The life the player gained. Gaining 0 life is no life gain event, so it adds nothing.
    LifeGained,
    /// The creatures the player controlled that died, by last known information: Bontu the
    /// Glorified's "a creature you controlled died this turn", Morbid's "a creature died this
    /// turn" summed over every player.
    CreaturesDied,
    /// The permanent cards put into the player's graveyard from anywhere: "you descended this
    /// turn" (Enterprising Scallywag).
    Descended,
    /// The crimes the player committed: "if you've committed a crime this turn" (Omenport
    /// Vigilante, Nimble Brigand).
    Crimes,
    /// Whether a permanent left the battlefield under the player's control: kept as yes or no
    /// (revolt, Fatal Push).
    PermanentsLeft,
    /// Whether a nonland permanent left the battlefield under the player's control: kept as yes
    /// or no (void, [`crate::Condition::VOID`]).
    NonlandsLeft,
    /// Whether the player cast a spell for its warp cost, whatever became of the spell: kept as
    /// yes or no ([CR 702.185c]): "Some effects refer to whether 'a spell was warped this turn.'
    /// This means that a spell was cast for its warp cost this turn." Void asks it
    /// ([`crate::Condition::VOID`]).
    ///
    /// [CR 702.185c]: https://yawgatog.com/resources/magic-rules/#R702185c
    SpellsWarped,
    /// Whether the player was dealt damage: kept as yes or no (bloodthirst's "if an opponent
    /// was dealt damage this turn", as Stormblood Berserker and Blood Ogre ask).
    DealtDamage,
    /// The mana the player spent to cast spells this turn (see CR 700.14): kept for
    /// [`Span::ThisTurn`] only. Bark-Knuckle Boxer's and Junkblade Bruiser's "whenever you
    /// expend 4" read it.
    ManaSpentOnSpells,
    /// The permanents the player sacrificed, wherever a replacement effect sent them: Sawblade
    /// Skinripper's "if you sacrificed one or more permanents this turn".
    PermanentsSacrificed,
    /// The lands that entered the battlefield under the player's control, tokens included: Earth
    /// Rumble Wrestlers's and Zimone, All-Questioning's "a land entered the battlefield under
    /// your control this turn".
    LandsEntered,
    /// The cards the player discarded, wherever a replacement effect sent them, such as the
    /// exile of madness: Green Goblin, Revenant's "for each card you've discarded this turn".
    CardsDiscarded,
    /// The creatures that entered the battlefield under the player's control, tokens included,
    /// whether or not they are still there: Spider-UK's "if two or more creatures entered the
    /// battlefield under your control this turn".
    CreaturesEntered,
    /// The artifacts that entered the battlefield under the player's control, tokens included,
    /// whether or not they are still there or still artifacts: Mechan Shieldmate's "as long as
    /// an artifact entered the battlefield under your control this turn", which counts itself.
    ArtifactsEntered,
    /// The combat damage the player was dealt, whatever it did to them: damage from a source
    /// with infect counts too, as damage to a planeswalker or battle does not. "If a player was
    /// dealt 6 or more combat damage this turn" (Sidequest: Play Blitzball) compares the most any
    /// player was dealt ([`crate::Amount::Most`]).
    CombatDamageTaken,
    /// The noncombat damage the player was dealt this turn, whatever its source or color, for
    /// Chandra's Incinerator's cost reduction. That is all the damage but what creatures deal in the
    /// combat damage step ([CR 120.2b]): "Damage may be dealt as an effect of a spell or ability."
    /// Each amount is as it was after replacement and prevention effects. Damage to a permanent the
    /// player controls is not counted.
    ///
    /// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
    NoncombatDamageTaken,
    /// The noncombat damage that sources of this color the player controlled dealt this turn, to
    /// players and permanents alike: "red sources you controlled dealt 4 or more noncombat damage
    /// this turn" (Temple of Power). Each source is judged as it deals the damage, by last known
    /// information if it has left ([CR 120.1]): "An object that deals damage is the source of that
    /// damage." The color is never [`ManaColor::Colorless`], which is no color (see CR 105.1).
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    NoncombatDamage(ManaColor),
    /// The permanents the filter accepts that entered the battlefield under the player's control,
    /// tokens included, whether or not they are still there or the filter still accepts them:
    /// Cloudspire Coordinator's "the number of Mounts and/or Vehicles that entered the
    /// battlefield under your control this turn". Each is judged as it entered, for the player it
    /// entered under the control of. One that left and returned counts again ([CR 400.7]): "An
    /// object that moves from one zone to another becomes a new object with no memory of, or
    /// relation to, its previous existence." Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    EnteredMatching(&'static Filter),
    /// The creatures the player controlled that were exiled this turn, tokens included, from
    /// whatever cause: Vren, the Relentless's "the number of creatures that were exiled under
    /// your opponents' control this turn". A description by card type alone "means a permanent
    /// of that card type or subtype on the battlefield" ([CR 109.2]), so a creature card exiled
    /// from another zone is not counted.
    ///
    /// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
    CreaturesExiled,
    /// The creatures that left the battlefield under the player's control, for whatever zone,
    /// tokens included: Kutzil's Flanker's "for each creature that left the battlefield under
    /// your control this turn". Each is judged by last known information as it leaves
    /// ([CR 608.2h]), and one that returned and left again counts twice. Phasing out is no
    /// leaving ([CR 702.26d]): "The phasing event doesn't actually cause a permanent to change
    /// zones".
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    /// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
    CreaturesLeft,
    /// Whether the player played a land or cast a spell from anywhere other than their hand:
    /// kept as yes or no. Spider-Man 2099's "if you've played a land or cast a spell this turn
    /// from anywhere other than your hand".
    PlayedFromElsewhere,
    /// Whether the player played a land or cast a spell from exile: kept as yes or no. Visions of
    /// Phyrexia's "if you didn't play a card from exile this turn".
    PlayedFromExile,
    /// Whether the player surveilled this turn ([CR 701.25a]): kept as yes or no. Darkblade
    /// Agent's "as long as you've surveilled this turn".
    ///
    /// [CR 701.25a]: https://yawgatog.com/resources/magic-rules/#R70125a
    Surveiled,
    /// Whether the player scried this turn ([CR 701.22a]): kept as yes or no. Beside
    /// [`Tally::Surveiled`] it is Desperate Futurescribe's "if you've scried or surveilled this
    /// turn" ([`crate::phrases::you_scried_or_surveilled`]). A scry 0 is no scry (see CR 701.22b).
    ///
    /// [CR 701.22a]: https://yawgatog.com/resources/magic-rules/#R70122a
    Scried,
    /// The cards that left the player's graveyard, for whatever zone: Essence Anchor's "if a card
    /// left your graveyard this turn". A token is no card ([CR 111.6]): "A token isn't a card".
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    CardsLeftGraveyard,
    /// The exhaust abilities the player began to activate, mana abilities included: Elvish
    /// Refueler's "as long as you haven't activated an exhaust ability this turn".
    ExhaustActivations,
    /// The loyalty abilities of planeswalkers the player activated: The Chain Veil's "if you didn't
    /// activate a loyalty ability of a planeswalker this turn". Each counts as it is activated, so
    /// it doesn't matter whether the ability resolved or whether the planeswalker is still on the
    /// battlefield. A copy of the ability on the stack was not activated ([CR 707.10]).
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    PlaneswalkerLoyaltyActivations,
    /// The abilities of cards in a graveyard that the player activated, mana abilities included:
    /// Laboratory Drudge's "if you've ... activated an ability of a card in a graveyard this turn".
    /// Each counts by where its card was as the player began to activate it ([CR 602.2a]), so it
    /// doesn't matter whether the cost exiled the card or whether the ability resolved. A special
    /// action is no ability, and a spell cast from a graveyard is none either.
    ///
    /// [CR 602.2a]: https://yawgatog.com/resources/magic-rules/#R6022a
    GraveyardActivations,
    /// The spells the player cast from their own hand, whatever became of them: Canyon Crab's "if
    /// you haven't cast a spell from your hand this turn". Each is counted as it becomes cast, by
    /// the zone it was in "before starting the process of casting" ([CR 601.2a]). So a spell cast
    /// from exile, a graveyard or another player's hand is not counted, and neither is a copy of
    /// a spell ([CR 707.10]): "a copy of a spell isn't cast".
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    SpellsCastFromHand,
    /// The spells the filter accepts that the player cast: Magebane Lizard's "the number of
    /// noncreature spells they've cast this turn". Each is judged as it becomes cast, for the
    /// player who cast it, so one that was countered since still counts, and a copy of a spell
    /// never does ([CR 707.10]): "a copy of a spell isn't cast". Kept for [`Span::ThisTurn`]
    /// only.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    SpellsCastMatching(&'static Filter),
    /// The instant and sorcery spells the player cast: Ral, Leyline Prodigy's "for each instant
    /// and sorcery spell you've cast this turn". Each is counted as it becomes cast
    /// ([CR 601.2i]): "the spell becomes cast." So one that was countered or is still on the stack
    /// counts, and a copy of a spell never does ([CR 707.10]): "a copy of a spell isn't cast".
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    InstantsAndSorceriesCast,
    /// The sources the player controlled that dealt damage, each once however often it did: Case
    /// of the Burning Masks's "three or more sources you controlled dealt damage this turn"
    /// ([CR 120.1]): "An object that deals damage is the source of that damage." Each is counted
    /// for the player who controlled it as it dealt the damage, wherever it is now, and a spell is
    /// one too. Damage that was prevented was not dealt (see CR 615.6). A permanent that left and
    /// returned is another source (see CR 400.7).
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    DamageSources,
    /// The creatures the player attacked with, each once however many combats it attacked in:
    /// Case of the Gateway Express's "three or more creatures attacked this turn", summed over
    /// every player. Only a declared attacker attacked ([CR 508.3a]): "triggers if that creature is
    /// declared as an attacker". One that has died or changed controller since still counts, and
    /// one that left, returned and attacked again counts again (see CR 400.7).
    /// [`Tally::AttackersDeclared`] counts a creature once for each time it is declared.
    ///
    /// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
    CreaturesAttacked,
    /// The objects the filter accepts that moved from one zone to another this turn
    /// ([`ZoneMoves`]): Case of the Gorgon's Kiss's "three or more creature cards were put into
    /// graveyards from anywhere this turn", Ember-Fist Zubera's "the number of Zubera that died
    /// this turn" and Barrin, Tolarian Archmage's "if a permanent was put into your hand from the
    /// battlefield this turn". An object that has moved again since still counts. Kept for
    /// [`Span::ThisTurn`] only.
    ZoneMoves(ZoneMoves),
    /// The cards the player owns that were put into exile, from any other zone and by anyone, face
    /// up or face down: "if a card was put into exile this turn" (Ashiok, Wicked Manipulator's
    /// Nightmares), summed over every player. A token and a copy of a spell are no cards
    /// ([CR 111.6]): "A token isn't a card".
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    CardsPutIntoExile,
    /// The energy counters the player paid or lost: Izzet Generatorium's "if you've paid or lost
    /// four or more {E} this turn" ([CR 107.14]): "To pay {E}, a player removes one energy counter
    /// from themselves." The sum of every payment, whatever it was for, so those made before the
    /// card that reads it arrived count too.
    ///
    /// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
    EnergyPaidOrLost,
    /// The counters of this kind, or of any with `None`, put on permanents under the player's
    /// control: Fairgrounds Trumpeter's "if a +1/+1 counter was put on a permanent under your
    /// control this turn". Whoever put them, each counts for the player who controlled the
    /// permanent as it was put there, whatever became of either since, and so do the counters a
    /// permanent enters with ([CR 122.6]): "an object that's given counters as it enters the
    /// battlefield." Kept for [`Span::ThisTurn`] only, and of +1/+1 counters and of all counters.
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    CountersPutOnYourPermanents(Option<CounterKind>),
    /// The counters of this kind removed from permanents the player controlled as they were
    /// removed, by a cost, an effect or a rule: Churning Reservoir's "an oil counter was removed
    /// from a permanent you controlled this turn". A permanent that leaves the battlefield takes
    /// its counters with it and none is removed ([CR 122.2]): "Counters on an object are not
    /// retained if that object moves from one zone to another. The counters are not “removed”;
    /// they simply cease to exist." Never of loyalty or defense counters, which damage removes
    /// too. Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 122.2]: https://yawgatog.com/resources/magic-rules/#R1222
    CountersRemoved(CounterKind),
    /// The damage the player was dealt, combat damage or not, whatever it did to them: Boarded
    /// Window's "if you were dealt 4 or more damage this turn". It sums all the damage of the
    /// turn, each amount as it was after replacement and prevention effects ([CR 120.8]): "If a
    /// source would deal 0 damage, it does not deal damage at all." Damage to a permanent the
    /// player controls is not counted. [`Tally::DealtDamage`] keeps only whether there was any,
    /// and [`Tally::CombatDamageTaken`] only the combat damage.
    ///
    /// [CR 120.8]: https://yawgatog.com/resources/magic-rules/#R1208
    DamageTaken,
    /// The counters of this kind that the player put on creatures: Sigardian Paladin's "as long
    /// as you've put one or more +1/+1 counters on a creature this turn". Each counts for the
    /// player who put it there, whoever controls the creature and whatever became of either
    /// since. A creature that enters with counters is given them by the player the effect names
    /// ([CR 122.6a]): "If the effect doesn’t specify a player, the object’s controller puts those
    /// counters on it." Kept for [`Span::ThisTurn`] only, and of +1/+1 counters only.
    ///
    /// [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a
    PutCounterOnCreature(CounterKind),
    /// "The number of +1/+1 counters this player put on creatures they controlled this turn":
    /// Iridescent Hornbeetle's "for each +1/+1 counter you've put on creatures under your control
    /// this turn". Of the counters of [`Tally::PutCounterOnCreature`], those the player put on a
    /// creature that was under their own control then, whatever became of it since. It counts
    /// counters, not placements, as they were after replacement effects, and those a creature
    /// enters with too ([CR 122.6]): "an object that's given counters as it enters the
    /// battlefield." Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    PlusOnePlacedOnOwnCreatures,
    /// The permanents the filter accepts that the player sacrificed, for whatever cost or effect
    /// and wherever a replacement effect sent them: Briarbridge Patrol's "if you sacrificed three
    /// or more Clues this turn". Each is judged as it last existed on the battlefield, for the
    /// player who controlled it and so sacrificed it ([CR 701.21a]): "To sacrifice a permanent,
    /// its controller moves it from the battlefield directly to its owner’s graveyard." Kept for
    /// [`Span::ThisTurn`] only.
    ///
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    SacrificedMatching(&'static Filter),
    /// The times the player searched their own library: Archive Trap's "if an opponent searched
    /// their library this turn". A search that found nothing counts, and so does one of only a
    /// portion of the library ([CR 701.23f]): "If searching a zone is replaced with searching a
    /// portion of that zone, any other instructions that refer to searching the zone still
    /// apply." A search of another player's library doesn't, and neither does one that an effect
    /// said the player can't make. Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 701.23f]: https://yawgatog.com/resources/magic-rules/#R70123f
    SearchedLibrary,
    /// The noncreature permanents the player controlled that a spell or ability an opponent
    /// controlled destroyed: Cobra Trap's "if a noncreature permanent under your control was
    /// destroyed this turn by a spell or ability an opponent controlled". Each is judged as it
    /// was destroyed, wherever a replacement effect then sent it. One that was sacrificed, or that
    /// regenerated or was otherwise saved, was not destroyed ([CR 701.8b]): "If a permanent is
    /// put into its owner’s graveyard for any other reason, it hasn’t been “destroyed.”" Kept for
    /// [`Span::ThisTurn`] only.
    ///
    /// [CR 701.8b]: https://yawgatog.com/resources/magic-rules/#R7018b
    NoncreatureDestroyedByOpponent,
    /// The creature spells the player cast that a spell or ability an opponent controlled
    /// countered: Summoning Trap's "if a creature spell you cast this turn was countered by a
    /// spell or ability an opponent controlled". A spell that didn't resolve because its targets
    /// were illegal wasn't countered, and a copy of a spell wasn't cast ([CR 707.10]): "a copy of
    /// a spell isn't cast". Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    CreatureSpellCounteredByOpponent,
    /// The creatures that dealt the player damage, combat damage or not, each once however often
    /// it did and whoever controlled it: Inferno Trap's "if you've been dealt damage by two or
    /// more creatures this turn". Each source is judged as it deals the damage, by last known
    /// information if it has left ([CR 120.1]): "An object that deals damage is the source of that
    /// damage." One that left and returned is another creature (see CR 400.7). Kept for
    /// [`Span::ThisTurn`] only.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    DistinctCreaturesDealtDamageTo,
    /// The creatures the player controlled that dealt combat damage to a player, any player, each
    /// once however often it did: Excess's "each creature you controlled that dealt combat damage
    /// to a player this turn". Each is counted for the player who controlled it as it dealt the
    /// damage, whatever became of it since ([CR 120.1]): "An object that deals damage is the source
    /// of that damage." One that left and returned is another creature (see CR 400.7), and damage
    /// to a planeswalker or a battle is dealt to no player. Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    CombatSourcesToPlayers,
    /// The opponents the player attacked, each once however many combats or creatures it was:
    /// Battlefront's "the number of opponents you attacked this turn", as Own the Day and Kurn,
    /// Son of Mogh say ([CR 508.6]): "A player has “attacked [a player]” if the first player
    /// declared one or more creatures as attackers attacking the second player." So an attack on a
    /// planeswalker or a battle attacks no player, and a creature put onto the battlefield
    /// attacking doesn't count (see CR 508.4). An opponent who has left the game since still does.
    /// [`crate::Amount::PlayersAttacked`] counts the opponents of one combat alone, and only in an
    /// attack trigger. Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
    OpponentsAttacked,
    /// The dilemmas the player faced ([CR 700.17]): "An effect that refers to the number of
    /// dilemmas a player has faced in a turn counts the number of spells and/or abilities the
    /// player has chosen one or more modes for that turn." Captain Benjamin Sisko's "for each
    /// dilemma you've faced this turn" and The Caretaker's "if you faced a dilemma this turn",
    /// which compares it with 1. A copy is no dilemma, since nobody chooses its modes.
    ///
    /// [CR 700.17]: https://yawgatog.com/resources/magic-rules/#R70017
    DilemmasFaced,
    /// The total mana value of the spells the player cast. Each spell's is added as it becomes
    /// cast ([CR 601.2i]): "the spell becomes cast." So one that was countered still counts, its
    /// {X} is the value announced for it ([CR 202.3e]): "X is treated as the number chosen for it
    /// while the object is on the stack", and a copy of a spell never counts ([CR 707.10]): "a
    /// copy of a spell isn't cast". Kept for [`Span::ThisTurn`] only. A resolving spell leaves
    /// itself out with [`crate::Amount::OTHER_SPELLS_CAST_MANA_VALUE`], as Call Forth the Tempest
    /// does.
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    SpellsCastManaValue,
    /// The greatest mana value among the spells the player cast that the filter accepts, and 0 with
    /// none: Rootha, Mastering the Moment's "the greatest mana value among instant and sorcery
    /// spells you've cast this turn". Each spell is judged and its mana value read as it becomes
    /// cast ([CR 601.2i]): "the spell becomes cast." So one that was countered still counts, its
    /// {X} is the value announced for it ([CR 202.3e]): "X is treated as the number chosen for it
    /// while the object is on the stack", and a copy of a spell never counts ([CR 707.10]): "a
    /// copy of a spell isn't cast". A spell of mana value 0 leaves it 0, so whether there was a
    /// spell is asked with [`crate::Condition::CastSpellThisTurn`]. The filter is read as for
    /// [`Tally::SpellsCastMatching`]. Of several players, their greatest are added up. Kept for
    /// [`Span::ThisTurn`] only.
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    GreatestCastManaValue(&'static Filter),
    /// The total power of the creatures the filter accepts that died under the player's control:
    /// Genesis of the Daleks's "the total power of Daleks that died this turn", summed over every
    /// player ([`crate::Amount::PowerDiedThisTurn`]). Each has the power it had just before it died
    /// ([CR 608.2h]): "if it's no longer in that zone, ... the effect uses the object's last known
    /// information." So a card that an effect has since returned still counts, and each token does.
    /// A power below zero lowers the total ([CR 107.1b]): "If a calculation or comparison needs to
    /// use a negative value, it does so." The filter is read as for [`Tally::ZoneMoves`]. Kept for
    /// [`Span::ThisTurn`] only.
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    PowerDied(&'static Filter),
    /// The different card types among the spells the player cast: April O'Neil, Hacktivist's "for
    /// each card type among spells you've cast this turn" ([CR 300.1]): "The card types are
    /// artifact, battle, conspiracy, creature, dungeon, enchantment, instant, kindred, land,
    /// phenomenon, plane, planeswalker, scheme, sorcery, and vanguard." An artifact creature
    /// spell counts both of its types, and a type that several spells have counts once. Each spell
    /// is judged as it becomes cast ([CR 601.2i]): "the spell becomes cast." So one that was
    /// countered still counts, and a copy of a spell never does ([CR 707.10]): "a copy of a spell
    /// isn't cast". Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 300.1]: https://yawgatog.com/resources/magic-rules/#R3001
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    SpellCardTypes,
    /// The tokens the player created: Thalisse, Reverent Medium's "the number of tokens you
    /// created this turn" and Idol of Oblivion's "if you created a token this turn". It counts the
    /// tokens there were once replacement effects had applied ([CR 111.2]): "The player who creates
    /// a token is its owner." So it counts one that has left the battlefield or changed controller
    /// since, and none that another player created and the player only controls. Kept for
    /// [`Span::ThisTurn`] only.
    ///
    /// [CR 111.2]: https://yawgatog.com/resources/magic-rules/#R1112
    TokensCreated,
    /// Nontoken permanents that player put onto the battlefield, whoever controls them and whatever
    /// became of them since: a land they played, a permanent spell of theirs that resolved, and a
    /// card an instruction had them put there. A permanent that returns as what exiled it leaves the
    /// battlefield counts for nobody. Arboria's "put a nontoken permanent onto the
    /// battlefield".
    PutNontoken,
    /// Number of spells this turn paid with mana from that subtype ([CR 601.2i], [CR 106.3]):
    /// each spell the player cast for which at least one mana from a permanent of that subtype was
    /// spent counts once as it becomes cast, even if countered or if several such mana were spent
    /// on it. A copy of a spell never counts ([CR 707.10]). Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    SpellsPaidFrom(crate::Subtype),
    /// The cards the player cycled, typecycling included ([CR 702.29c]): "'When you cycle this card'
    /// means 'When you discard this card to pay an activation cost of a cycling ability.'" Each
    /// counts as its cost is paid, whatever becomes of the ability, and a card cycled twice counts
    /// twice. Spellpyre Phoenix's "if you cycled two or more cards this turn", and with
    /// [`crate::CostedAbilities::FreeCycling`] Gavi, Nest Warden's "the first card you cycle each
    /// turn".
    ///
    /// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
    CardsCycled,
    /// The dice the player rolled, whatever their results ([CR 706.1]). Each die of a roll counts,
    /// and a die that an effect had them ignore was never rolled ([CR 706.6]). The Space Family
    /// Goblinson's "as long as you've rolled three or more dice this turn". Kept for
    /// [`Span::ThisTurn`] only.
    ///
    /// [CR 706.1]: https://yawgatog.com/resources/magic-rules/#R7061
    /// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
    DiceRolled,
    /// The Attractions the player visited ([CR 701.52a]): "each of those Attractions has been
    /// “visited”". One visited twice is still one Attraction, one that has left the battlefield still
    /// counts, and one that left and came back is a new object ([CR 400.7]). "The number of
    /// Attractions you've visited this turn". Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 701.52a]: https://yawgatog.com/resources/magic-rules/#R70152a
    AttractionsVisited,
    /// The dice among [`Tally::DiceRolled`] whose final result, after every modifier, was this
    /// number, on a die with any number of faces ([CR 706.2]). Eelectrocute's "as long as you've
    /// rolled a 6 this turn". Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
    RolledValue(i64),
    /// The spells and abilities the player controlled that caused a player to guess, or to group
    /// cards or permanents into a pile ([CR 700.3]): "Some effects cause objects to be temporarily
    /// grouped into piles." Each counts once, as the first such instruction of it is followed,
    /// however many players it asks and however many piles are made. One that finds nothing to
    /// group, or nobody to guess, is not counted. One pile is enough: exiling several cards "in a
    /// face-down pile" counts too, as Expose the Culprit and Parallel Thoughts do. The Celestial
    /// Toymaker, summed over every player.
    ///
    /// [CR 700.3]: https://yawgatog.com/resources/magic-rules/#R7003
    GuessesAndPiles,
    /// The different card types among the permanents the player sacrificed: Korvold, Gleeful
    /// Glutton's "for each card type among permanents you've sacrificed this turn". Each permanent
    /// is judged as it last existed on the battlefield ([CR 608.2h]): "the effect uses the object's
    /// last known information." So a token counts, an artifact creature counts both of its types,
    /// and a type that several of them had counts once. Kindred is a card type too, but a supertype
    /// such as legendary is none (see CR 300.1). Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    SacrificedTypes,
    /// Whether the player was dealt combat damage by a creature with this name, 1 or 0: Gollum,
    /// Obsessed Stalker's "each opponent dealt combat damage this game by a creature named Gollum,
    /// Obsessed Stalker". The creature's name is read as it deals the damage, so a copy with that
    /// name counts and a face-down card with it does not, whoever controlled the creature and
    /// whatever became of it since. Damage to a planeswalker or a battle is dealt to no player (see
    /// CR 120.1). Kept for [`Span::ThisGame`] only. The name is behind a
    /// reference of one word, so a [`Tally`] stays as small as its other entries make it.
    CombatVictimsByName(&'static &'static str),
    /// Count tokens created matching at creation ([CR 111.2]): "The player who creates a token is
    /// its owner. The token enters the battlefield under that player's control." The tokens that
    /// the filter accepts and that the player created this turn, each judged once as it was
    /// created, even if it has left or changed since: Vazi, Keen Negotiator's "the number of
    /// Treasure tokens you created this turn". A token whose control the player later gained was
    /// created by another player. Kept for [`Span::ThisTurn`] only.
    ///
    /// [CR 111.2]: https://yawgatog.com/resources/magic-rules/#R1112
    CreatedMatching(&'static Filter),
    /// "Lands this player tapped for mana this turn" ([CR 106.12]): "To 'tap [a permanent] for
    /// mana' is to activate a mana ability of that permanent that includes the {T} symbol in its
    /// activation cost." Each activation counts, also one that adds no mana, and a land untapped and
    /// tapped again counts twice, whatever became of the land. Desolation's "each player who tapped a land
    /// for mana this turn", which also counts what was tapped before it entered.
    ///
    /// [CR 106.12]: https://yawgatog.com/resources/magic-rules/#R10612
    LandsTappedForMana,
    /// "Damage dealt to this player this turn by matching sources": the total of all of it, once
    /// replacement and prevention effects have applied, combat damage or not. The filter is read of
    /// each source as it deals the damage ([CR 120.1]), "An object that deals damage is the source of
    /// that damage.", for the player dealt it. An artifact creature is an artifact, and what became
    /// of a source later changes nothing. Kept for [`Span::ThisTurn`] only. Reverse Polarity.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    DamageTakenFrom(&'static Filter),
}

/// The moves between zones that a [`Tally::ZoneMoves`] counts, for each player.
///
/// A permanent that leaves the battlefield is judged as it last existed there, tokens included, as
/// a trigger on such a move judges it ([CR 603.10a]): "Some zone-change triggers look back in
/// time. These are leaves-the-battlefield abilities". From anywhere, a card is judged as the card it is in the
/// graveyard, and a filter of cards says `Filter::Not(&Filter::Token)` ([CR 111.6]): "A token isn't
/// a card". A copy of a spell never counts.
///
/// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ZoneMoves {
    /// What moved.
    pub filter: &'static Filter,
    /// The zone it left, or `None` for any.
    pub from: Option<Zone>,
    /// Whether what left the battlefield is left out, where `from` is `None`: "from anywhere other
    /// than the battlefield".
    pub elsewhere: bool,
    /// The zone it was put into: a graveyard, or a hand from the battlefield. [`Zone::Nowhere`]
    /// is any other zone than the graveyard it left ([`ZoneMoves::left_graveyard`]).
    pub to: Zone,
    /// Whether it counts for the player who controlled it as it left the battlefield, rather than
    /// for its owner, whose hand or graveyard it was put into.
    pub controlled: bool,
}

impl ZoneMoves {
    /// The creatures and other permanents the filter accepts that died, for the player who
    /// controlled each: "for each nontoken creature that died under your control this turn" (Vile
    /// Redeemer) ([CR 700.4]): "The term dies means 'is put into a graveyard from the
    /// battlefield.'"
    ///
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const fn died(filter: &'static Filter) -> ZoneMoves {
        ZoneMoves {
            filter,
            from: Some(Zone::Battlefield),
            elsewhere: false,
            to: Zone::Graveyard,
            controlled: true,
        }
    }

    /// The objects put into the player's graveyard, from the zone `from` or from anywhere,
    /// whoever controlled them: "for each nontoken creature put into your graveyard from the
    /// battlefield this turn" (Caller of the Claw).
    pub const fn put_into_graveyard(filter: &'static Filter, from: Option<Zone>) -> ZoneMoves {
        ZoneMoves {
            filter,
            from,
            elsewhere: false,
            to: Zone::Graveyard,
            controlled: false,
        }
    }

    /// The cards put into the player's graveyard from anywhere other than the battlefield: "if three
    /// or more cards were put into your graveyard from anywhere other than the battlefield this
    /// turn" (Dimir Strandcatcher). No card of a merged or melded permanent that died counts, since
    /// each was put there from the battlefield (see CR 731.3).
    pub const fn put_into_graveyard_from_elsewhere(filter: &'static Filter) -> ZoneMoves {
        ZoneMoves {
            elsewhere: true,
            ..ZoneMoves::put_into_graveyard(filter, None)
        }
    }

    /// The permanents put into the player's hand from the battlefield: "if a permanent was
    /// returned to your hand from the battlefield this turn" (Miles O'Brien, Transporter Ops). A
    /// token goes there too, before it ceases to exist (see CR 111.7).
    pub const fn put_into_hand(filter: &'static Filter) -> ZoneMoves {
        ZoneMoves {
            filter,
            from: Some(Zone::Battlefield),
            elsewhere: false,
            to: Zone::Hand,
            controlled: false,
        }
    }

    /// The cards the filter accepts that left the player's graveyard, for whatever zone: Syrix,
    /// Carrier of the Flame's "if a creature card left your graveyard this turn". Each is judged
    /// as the card it was in the graveyard. A token is no card (see CR 111.6), and never counts.
    pub const fn left_graveyard(filter: &'static Filter) -> ZoneMoves {
        ZoneMoves {
            filter,
            from: Some(Zone::Graveyard),
            elsewhere: false,
            to: Zone::Nowhere,
            controlled: false,
        }
    }

    /// Whether this counts what left a graveyard ([`ZoneMoves::left_graveyard`]).
    pub const fn is_from_graveyard(self) -> bool {
        matches!(self.to, Zone::Nowhere)
    }

    /// Whether a game keeps this count: of moves into a graveyard, by controller only from the
    /// battlefield, where an object has one, of moves from the battlefield into a hand, and of
    /// moves from a graveyard to anywhere.
    pub const fn is_kept(self) -> bool {
        let left_battlefield = matches!(self.from, Some(Zone::Battlefield));
        if self.elsewhere && (self.from.is_some() || self.controlled) {
            return false;
        }
        if self.is_from_graveyard() {
            return matches!(self.from, Some(Zone::Graveyard)) && !self.controlled;
        }
        if matches!(self.to, Zone::Graveyard) {
            left_battlefield || !self.controlled
        } else {
            matches!(self.to, Zone::Hand) && left_battlefield && !self.controlled
        }
    }
}

/// When a [`Tally`] is counted over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Span {
    /// This turn, until it ends.
    ThisTurn,
    /// The turn before this one, whoever's turn it was.
    LastTurn,
    /// Since the game began: only [`Tally::SpellsCast`] and [`Tally::CombatVictimsByName`] are
    /// kept so long.
    ThisGame,
    /// Since the last turn of the player it is counted for ended, or since the game began for one
    /// who has had no turn: only [`Tally::CombatDamageTaken`] is kept so. Marchesa, Resolute
    /// Monarch's "if you haven't been dealt combat damage since your last turn".
    SinceYourLastTurn,
    /// That seat's preceding turn: the most recent turn of the player it is counted for to have
    /// ended, whoever's turns came after it, an extra turn included. Nothing happened in it for a
    /// player who has had no turn. Only [`Tally::SpellsCast`] and [`Tally::PutNontoken`] are kept
    /// so. Arboria's "during their last turn".
    LastOwnTurn,
}

impl Tally {
    /// Whether the tally is kept only as whether it happened, not how often: a flag kind may
    /// only be compared with 0 or 1 ([`Tally::flag_test`]).
    #[inline]
    pub const fn is_flag(self) -> bool {
        matches!(
            self,
            Tally::PermanentsLeft
                | Tally::NonlandsLeft
                | Tally::SpellsWarped
                | Tally::DealtDamage
                | Tally::PlayedFromElsewhere
                | Tally::PlayedFromExile
                | Tally::Surveiled
                | Tally::Scried
        )
    }

    /// Whether comparing this tally by `comparison` with `n` asks only whether it happened:
    /// `Some(true)` for "it happened" (at least 1, more than 0), `Some(false)` for "it didn't"
    /// (exactly 0, less than 1), and `None` for a comparison that needs the number. A flag kind
    /// ([`Tally::is_flag`]) answers every comparison it may appear in, and
    /// [`Tally::LifeGained`] answers these two from whether the player gained life at all, so
    /// a game whose cards ask only that keeps no count of it.
    #[inline]
    pub const fn flag_test(self, comparison: Comparison, n: i64) -> Option<bool> {
        if !self.is_flag() && !matches!(self, Tally::LifeGained) {
            return None;
        }
        match (comparison, n) {
            (Comparison::AtLeast, 1) | (Comparison::MoreThan, 0) => Some(true),
            (Comparison::Equal, 0) | (Comparison::LessThan, 1) => Some(false),
            _ => None,
        }
    }

    /// [`Tally::flag_test`] of the tally of `span`: only this turn's tally is kept as a flag,
    /// so a comparison of last turn's always needs the number.
    #[inline]
    pub const fn reads_flag(self, span: Span, comparison: Comparison, n: i64) -> Option<bool> {
        match span {
            Span::ThisTurn => self.flag_test(comparison, n),
            Span::LastTurn | Span::ThisGame | Span::SinceYourLastTurn | Span::LastOwnTurn => None,
        }
    }

    /// Whether a tally of `span` is kept at all: a flag kind only this turn, and only
    /// [`Tally::SpellsCast`] and [`Tally::CombatVictimsByName`] for the whole game,
    /// [`Tally::CombatDamageTaken`] since a player's last turn, or [`Tally::SpellsCast`] and
    /// [`Tally::PutNontoken`] of a player's own last turn.
    #[inline]
    pub const fn kept_for(self, span: Span) -> bool {
        match span {
            Span::ThisTurn => {
                matches!(
                    self,
                    Tally::CountersPutOnYourPermanents(None | Some(CounterKind::PlusOne))
                        | Tally::PutCounterOnCreature(CounterKind::PlusOne)
                ) || !matches!(
                    self,
                    Tally::CountersPutOnYourPermanents(_)
                        | Tally::PutCounterOnCreature(_)
                        | Tally::CombatVictimsByName(_)
                )
            }
            Span::LastTurn => {
                !self.is_flag()
                    && !matches!(
                        self,
                        Tally::ManaSpentOnSpells
                            | Tally::EnteredMatching(_)
                            | Tally::SpellsCastMatching(_)
                            | Tally::SacrificedMatching(_)
                            | Tally::CountersPutOnYourPermanents(_)
                            | Tally::PutCounterOnCreature(_)
                            | Tally::PlusOnePlacedOnOwnCreatures
                            | Tally::CountersRemoved(_)
                            | Tally::DiceRolled
                            | Tally::AttractionsVisited
                            | Tally::RolledValue(_)
                            | Tally::ZoneMoves(_)
                            | Tally::SearchedLibrary
                            | Tally::NoncreatureDestroyedByOpponent
                            | Tally::CreatureSpellCounteredByOpponent
                            | Tally::DistinctCreaturesDealtDamageTo
                            | Tally::CombatSourcesToPlayers
                            | Tally::OpponentsAttacked
                            | Tally::SpellsCastManaValue
                            | Tally::GreatestCastManaValue(_)
                            | Tally::PowerDied(_)
                            | Tally::SpellCardTypes
                            | Tally::SacrificedTypes
                            | Tally::CombatVictimsByName(_)
                            | Tally::TokensCreated
                            | Tally::SpellsPaidFrom(_)
                            | Tally::CreatedMatching(_)
                            | Tally::DamageTakenFrom(_)
                    )
            }
            Span::ThisGame => {
                matches!(self, Tally::SpellsCast | Tally::CombatVictimsByName(_))
            }
            Span::SinceYourLastTurn => matches!(self, Tally::CombatDamageTaken),
            Span::LastOwnTurn => matches!(self, Tally::SpellsCast | Tally::PutNontoken),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_tally_answers_only_whether_it_happened() {
        assert_eq!(
            Tally::PermanentsLeft.flag_test(Comparison::AtLeast, 1),
            Some(true)
        );
        assert_eq!(
            Tally::DealtDamage.flag_test(Comparison::Equal, 0),
            Some(false)
        );
        assert_eq!(
            Tally::PermanentsLeft.flag_test(Comparison::AtLeast, 2),
            None
        );
        assert_eq!(
            Tally::LifeGained.flag_test(Comparison::MoreThan, 0),
            Some(true)
        );
        assert_eq!(Tally::LifeGained.flag_test(Comparison::AtLeast, 3), None);
        assert_eq!(Tally::SpellsCast.flag_test(Comparison::Equal, 0), None);
    }
}
