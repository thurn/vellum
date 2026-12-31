//! [`RuleKind`]: the kinds of rule change the engine has code for.
//!
//! Implements: none. Names the kinds that the parent module finds in card definitions.

/// What the rules check a rule change at: the kinds of change the engine has code for,
/// each read where the rule it changes is applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleKind {
    /// Some players may cast some spells only when they could cast a sorcery (see CR 307.1).
    CastOnlyAsSorcery,
    /// Some players may cast some spells any time they could cast an instant, as though the spells
    /// had flash (see CR 702.8a).
    CastAsInstant,
    /// Some players can't cast some spells (see [CR 601.3]): "A player can begin to cast a spell
    /// only if a rule or effect allows that player to cast it and no rule or effect prohibits
    /// that player from casting it."
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CantCast,
    /// The loyalty abilities of the permanent with the ability, or of those that a filter accepts
    /// among the ones a player controls, may be activated any time that player could cast an
    /// instant. The usual timing is "during a main phase of their
    /// turn" (see [CR 606.3]).
    ///
    /// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
    LoyaltyAsInstant,
    /// The creature with the ability, or the one a resolving effect targeted, can't be declared
    /// as a blocker (see [CR 509.1a]): "The defending player chooses which creatures they
    /// control, if any, will block."
    ///
    /// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
    CantBlock,
    /// The creature with the ability can't be declared as an attacker, or only against a
    /// defending player who controls a permanent of a kind (see [CR 508.1c]): "The active player
    /// checks each creature they control to see whether it's affected by any restrictions
    /// (effects that say a creature can't attack, or that it can't attack unless some
    /// condition is met)."
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CantAttack,
    /// Some players can't activate the activated abilities other than mana abilities of the
    /// sources with the card name the permanent that makes the change chose as it entered
    /// (see [CR 602.5]): "A player can't begin to activate an ability that's prohibited from
    /// being activated."
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateNamed,
    /// Some players can't activate the activated abilities other than mana abilities of the
    /// permanents a filter accepts, read for the controller of the permanent that makes the
    /// change (see [CR 602.5]): "A player can't begin to activate an ability that's prohibited
    /// from being activated."
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateFiltered,
    /// Some players can't activate any activated ability, mana abilities among them, of the
    /// permanents a filter accepts, as "Activated abilities of artifacts can't be activated."
    /// says (see [CR 602.5]). Kept apart from [`RuleKind::CantActivateFiltered`] so that
    /// finding mana sources, which every payment does, asks one set that is empty in a game
    /// whose cards stop no mana ability.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateMana,
    /// Some players can't activate any activated ability, mana abilities among them, of the
    /// sources with the card name the permanent that makes the change chose as it entered, as
    /// "Activated abilities of sources with the chosen name can't be activated." says (see
    /// [CR 602.5]). Kept apart from [`RuleKind::CantActivateNamed`], which leaves mana abilities,
    /// and from [`RuleKind::CantActivateMana`], which reaches permanents alone: this one stops a
    /// source in any zone, so finding the mana a hand or a graveyard makes asks it too.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateNamedMana,
    /// Some players can't activate any activated ability but mana abilities and loyalty abilities,
    /// of any source in any zone (see CR 602.5). Asked of each ability, where the other bans are
    /// asked of each source.
    CantActivateExceptLoyalty,
    /// The spell can't be countered (see [CR 701.6a]): "To counter a spell or ability means to
    /// cancel it, removing it from the stack." The mask for this kind includes both rules
    /// that apply to one spell and rules that apply to players' spells.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    CantBeCountered,
    /// What casting some spells costs some players changes (see [CR 601.2f]): "The total cost is
    /// the mana cost or alternative cost (as determined in rule 601.2b), plus all additional
    /// costs and cost increases, and minus all cost reductions." Asked of each permanent
    /// whose static ability makes one, with its condition, as the total cost is found.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    SpellCost,
    /// Some players may cast some spells from a zone without paying their mana costs, an
    /// alternative cost (see [CR 118.9]): "An alternative cost is a cost listed in a spell's
    /// text, or applied to it from another effect, that its controller may pay rather than
    /// paying the spell's mana cost." Only a cost of no mana is checked.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    AlternativeCost,
    /// The spells some players cast, or the cards in their hands, have a keyword that names
    /// another way to pay for them ([`vellum_card::Governed::KeyedCost`], [`vellum_card::Governed::GrantWarp`]), an alternative cost too (see CR 118.9). Its cost is one of
    /// the game's [`crate::GameTable::keyed_grants`].
    KeyedCost,
    /// The spells some players cast have delve, convoke or improvise
    /// ([`vellum_card::Governed::GrantPayment`]), read as their total cost is paid (see CR 601.2h).
    GrantPayment,
    /// The spells some players cast have the indexed triggered ability on the stack as they are
    /// cast ([`vellum_card::Governed::GrantCastAbility`]), such as demonstrate (see CR 601.2i,
    /// see CR 702.144a).
    GrantCastAbility,
    /// Some players may pay 2 life rather than each symbol of a color in a cost they pay
    /// ([`vellum_card::Governed::LifeForMana`]), read as the cost is paid (see CR 107.4f).
    LifeForMana,
    /// Some players may pay life for mana whenever they could activate a mana ability
    /// ([`vellum_card::Governed::PayLifeForMana`]), read as mana is sought (see CR 117.1d).
    PayLifeForMana,
    /// The spells some players cast have emerge, with an emerge cost equal to their mana cost
    /// ([`vellum_card::Governed::GrantEmerge`]), an alternative cost (see CR 118.9).
    GrantEmerge,
    /// The cards some players own, outside the battlefield, have madness, with a madness cost equal
    /// to their mana cost ([`vellum_card::Governed::GrantMadness`]), read as one is discarded (see
    /// CR 702.35a).
    GrantMadness,
    /// The spells some players control have rebound ([`vellum_card::Governed::GrantRebound`]), read
    /// as one finishes resolving (see CR 702.88a).
    GrantRebound,
    /// The spells some players control have split second
    /// ([`vellum_card::Governed::GrantSplitSecond`]), read of the spells on the stack as casts and
    /// activations are offered (see CR 702.61a).
    GrantSplitSecond,
    /// The spells some players cast have conspire ([`vellum_card::Governed::GrantConspire`]), read
    /// as a cast is offered and as the spell becomes cast (see CR 702.78a).
    GrantConspire,
    /// The spells some players cast have casualty ([`vellum_card::Governed::GrantCasualty`]), read
    /// where [`RuleKind::GrantConspire`] is.
    GrantCasualty,
    /// The spells some players cast gain offspring ([`vellum_card::Governed::GrantOffspring`]),
    /// read as a cast is offered and as the spell becomes cast (see CR 702.175a–b).
    GrantOffspring,
    /// The spells some players cast have sticker kicker
    /// ([`vellum_card::Governed::GrantStickerKicker`]), read as a cast is offered (see CR 702.33h).
    GrantStickerKicker,
    /// As an additional cost to cast matching spells, players may pay any amount of mana for
    /// additional counters on the entering permanent ([`vellum_card::Governed::PayMoreForCounters`]).
    PayMoreForCounters,
    /// The spells some players cast have replicate, for their mana cost
    /// ([`vellum_card::Governed::GrantReplicate`], see CR 702.56a) or for a written cost
    /// ([`vellum_card::Governed::GrantReplicateCost`]).
    GrantReplicate,
    /// A change to some players themselves ([`vellum_card::PlayerRules`]): their life totals
    /// can't change (see CR 119.8), or they have protection from everything (see CR 702.16j). Each
    /// rule asked about reads which changes it makes.
    Player,
    /// The creature with this ability can block any number of attackers (see CR 509.1a).
    BlockAnyNumber,
    /// Damage can't be prevented (see CR 615.12).
    CantPreventDamage,
    /// Prevent all damage that would be dealt by matching sources (see CR 615.1a).
    PreventDamageBy,
    /// The affected players skip a named step, or every phase of one kind (see CR 500.11).
    SkipStep,
    /// The permanent with this ability, or one an effect names, stays tapped during its
    /// controller's untap step.
    StaysTapped,
    /// The affected player may spend mana as though it were mana of any color to activate
    /// abilities of permanents accepted by the rule's filter, or mana of any type to activate
    /// those of the permanent that says so ([`vellum_card::Governed::SpendAnyTypeToActivate`]).
    SpendAsAnyColor,
    /// The affected player may spend mana of any type to cast the spells accepted by the rule's
    /// filter.
    SpendAnyTypeToCast,
    /// Mana of any type may pay the mana cost of one spell that the player casts, the one they
    /// choose. Only a resolved effect makes it, and the spell ends it ([`State::use_up_rule`]).
    ///
    /// [`State::use_up_rule`]: crate::State::use_up_rule
    SpendAnyTypeForOneSpell,
    /// The affected player may spend mana as though it were mana of any color to cast the spells
    /// accepted by the rule's filter.
    SpendAsAnyColorToCast,
    /// The affected player may spend mana as though it were mana of any color for every cost.
    SpendAsAnyColorForAnything,
    /// Each creature able to block the creature this is about must block it (see
    /// [CR 509.1c]): "The defending player checks each creature they control to see whether
    /// it's affected by any requirements (effects that say a creature must block, or that it
    /// must block if some condition is met)." About the creature with the ability, the one
    /// its Aura or Equipment is attached to, or one an effect names.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    MustBlock,
    /// The creature this is about must be blocked if able (see CR 509.1c), a requirement
    /// obeyed when one or more creatures block it.
    MustBeBlocked,
    /// The creature this is about attacks each combat if able, or attacks some players this
    /// turn if able ([`vellum_card::Governed::AttacksPlayerIfAble`]) (see [CR 508.1d]): "The active
    /// player checks each creature they control to see whether it's affected by any
    /// requirements (effects that say a creature attacks if able, or that it attacks if some
    /// condition is met)."
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    MustAttack,
    /// The creature this is about can't attack alone, block alone, or either (see
    /// CR 508.1c, see CR 509.1b): restrictions on a declaration in which it is the only
    /// creature. Or it can only attack alone: a restriction on one in which it isn't.
    Alone,
    /// No more than a number of creatures can attack, or block, each combat (see CR 508.1c,
    /// see CR 509.1b). A rule of every player, kept with the other players' rules.
    CombatLimit,
    /// Creatures can't attack the players this applies to unless their controller pays a cost
    /// for each (see [CR 508.1h]): "If any of the chosen creatures require paying costs to
    /// attack, or if any optional costs to attack were chosen, the active player determines
    /// the total cost to attack." A rule of the defending player.
    ///
    /// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
    AttackCost,
    /// Creatures can't block unless their controller, one of the players this applies to, pays a
    /// cost for each (see [CR 509.1d]): "If any of the chosen creatures require paying costs to
    /// block, the defending player determines the total cost to block." A rule of every player,
    /// kept with the other players' rules.
    ///
    /// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
    BlockCost,
    /// The creature this is about can't attack or block unless its controller pays a cost
    /// ([`vellum_card::Governed::CombatCostOn`], [`vellum_card::Governed::CombatCostOnBy`]), or
    /// can't attack unless its controller does ([`vellum_card::Governed::AttackCostOn`], see CR 508.1h, see CR 509.1d).
    CombatCostOn,
    /// Each attacker assigned to this blocker must pass its filter (see CR 509.1b).
    BlocksOnly,
    /// The players this applies to may play more lands each turn (see [CR 305.2]): "A player
    /// can normally play one land during their turn; however, continuous effects may increase
    /// this number." Each permanent that makes one adds its number.
    ///
    /// [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
    ExtraLandPlays,
    /// The players this applies to can't play lands ([`vellum_card::Governed::PlayLands`]), whatever
    /// lets them play one (see CR 101.2).
    CantPlayLands,
    /// The creature this is about is goaded (see [CR 701.15b]): it "attacks each combat if
    /// able and attacks a player other than the controller of the permanent, spell, or
    /// ability that caused it to be goaded if able". Only an effect starts it, once for each
    /// player who goads the creature ([`crate::State::goaders`]).
    ///
    /// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
    Goaded,
    /// The creatures a filter accepts, read for the controller of the permanent with the
    /// ability, can't be declared as attackers, as "Creatures you control can't attack." says
    /// (see [CR 508.1c]): "The active player checks each creature they control to see whether
    /// it's affected by any restrictions". Asked of each permanent whose static ability makes
    /// it, not of the creature, so a game with none asks nothing more of a creature than
    /// [`RuleKind::CantAttack`] does.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CreaturesCantAttack,
    /// The players this applies to can't attack with creatures matching the rule's filter
    /// (see [CR 508.1c]): "The active player checks each creature they control to see whether
    /// it's affected by any restrictions". A player rule found with the layers and read for the
    /// creature's controller as attackers are declared.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    PlayerCantAttack,
    /// The creatures a filter accepts can't attack the controller of the permanent with the
    /// ability, nor a planeswalker that player controls, or a creature can't attack its owner
    /// ([`vellum_card::Governed::AttackItsOwner`]) or a player it already attacked this turn
    /// ([`vellum_card::Governed::CannotRepeatDefender`]) (see [CR 508.1c]): "The active player checks
    /// each creature they control to see whether it's affected by any restrictions". The
    /// declaration of attackers asks it of each creature and each player it could attack.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CantAttackYou,
    /// Some players can't cast the spells with the card name the permanent that makes the
    /// change chose as it entered (see [CR 601.3]): "A player can begin to cast a spell only if
    /// a rule or effect allows that player to cast it and no rule or effect prohibits that
    /// player from casting it."
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CantCastNamed,
    /// The players this applies to may play land cards from their graveyard or the top of
    /// their library, as the rule's zone says (see [CR 116.2a]): "To play a land, a player
    /// puts that land onto the battlefield from the zone it was in (usually that player's
    /// hand)."
    ///
    /// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
    PlayLandsFrom,
    /// Spells controlled by an affected player can't be countered, nor abilities if the rule
    /// is [`vellum_card::Governed::CounterAny`] (see CR 701.6a).
    SpellsCantBeCountered,
    /// Some players can't cast matching spells from particular zones (see CR 601.3), or can't
    /// play any card from them ([`vellum_card::Governed::PlayFromZone`]).
    CantCastFromZone,
    /// Matching cards can't enter the battlefield from particular zones (see CR 101.2).
    CantEnterFromZone,
    /// Per-turn spell limits for affected players.
    SpellCap,
    /// The subset of spell costs paid once per spell the caster already cast this turn.
    SpellCountTax,
    /// The players this applies to may cast the top card of their library if the rule's
    /// filter accepts the spell (see [CR 601.3]): "A player can begin to cast a spell only if
    /// a rule or effect allows that player to cast it".
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastFromLibraryTop,
    /// The players this applies to may plot the top card of their library if it is no land, for
    /// its mana cost or its own plot cost (see [CR 702.170f]): "An effect may allow the plot
    /// ability of a card to function in a zone other than a player’s hand."
    ///
    /// [CR 702.170f]: https://yawgatog.com/resources/magic-rules/#R702170f
    PlotFromLibraryTop,
    /// The players this applies to may look at the top card of one opponent's library any time and
    /// play it (see CR 601.3). Only a resolved effect starts it, with that opponent's seat as its
    /// number ([`crate::state::Continuous::RuleBy`]).
    PlayOpponentLibraryTop,
    /// The creature this is about can't be blocked (see [CR 509.1b]): "The defending player
    /// checks each creature they control to see whether it's affected by any restrictions".
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BeBlocked,
    /// What activating some sources' abilities costs changes ([`vellum_card::AbilityCost`]).
    AbilityCost,
    /// What unlocking a door costs some players changes (see CR 116.2m)
    /// ([`vellum_card::Governed::UnlockCosts`]).
    UnlockCost,
    /// What turning a face-down creature with morph face up costs some players changes (see
    /// CR 702.37e) ([`vellum_card::Governed::MorphCost`]).
    MorphCost,
    /// The creatures this is about can be blocked only by the creatures a filter accepts or
    /// refuses, only by enough or few enough creatures, or by no creature with greater power
    /// (see [CR 509.1b]): "The defending player checks each creature they control to see
    /// whether it's affected by any restrictions (effects that say a creature can't block, or
    /// that it can't block unless some condition is met). If any restrictions are being
    /// disobeyed, the declaration of blockers is illegal."
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BlockedBy,
    /// The creatures this is about can attack as though they didn't have defender (see
    /// [CR 702.3b]): "A creature with defender can't attack." Asked of the creature, and of
    /// permanents or emblems whose static ability says it of a filter of creatures.
    ///
    /// [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
    IgnoresDefender,
    /// The creature this is about can attack only the named players as though it didn't have
    /// defender (see CR 702.3b, see CR 508.1c): asked of the creature for each defending player.
    IgnoresDefenderAgainst,
    /// The creatures this is about can attack as though they had haste (see CR 302.6, see
    /// CR 702.10b), every defender or some players and their planeswalkers. Asked of a creature
    /// that is summoning sick, of its own, of an Aura's and of a permanent's static ability about
    /// a filter of creatures.
    AttacksAsThoughHasty,
    /// The permanent this is about may stay tapped: its controller chooses whether it untaps
    /// during their untap step (see CR 502.3), as "You may choose not to untap this artifact
    /// during your untap step." says.
    MayStayTapped,
    /// Some players' maximum hand size is a number other than seven, or changes by a number
    /// (see CR 402.2).
    MaximumHandSize,
    /// The creatures this is about assign combat damage equal to their toughness, assign none,
    /// or may assign it as though they weren't blocked, rather than as usual (see [CR 510.1a]): "Each
    /// attacking creature and each blocking creature assigns combat damage equal to its
    /// power." Asked of the creature, and of the permanents that say it of the creatures a
    /// filter accepts ("Each creature assigns combat damage equal to its toughness rather than
    /// its power.").
    ///
    /// [CR 510.1a]: https://yawgatog.com/resources/magic-rules/#R5101a
    AssignsCombatDamage,
    /// The creature this is about blocks one attacker if able (see [CR 509.1c]): "The
    /// defending player checks each creature they control to see whether it's affected by any
    /// requirements (effects that say a creature must block, or that it must block if some
    /// condition is met)." Only a resolving effect starts it, about the blocker and the
    /// attacker together ([`crate::state::Continuous::RuleWith`]).
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    BlocksIfAble,
    /// The legend rule doesn't apply to the permanents a filter accepts, read for the
    /// controller of the permanent with the ability (see [CR 704.5j]): "If two or more legendary
    /// permanents with the same name are controlled by the same player, that player chooses one
    /// of them, and the rest are put into their owners' graveyards."
    ///
    /// [CR 704.5j]: https://yawgatog.com/resources/magic-rules/#R7045j
    NoLegendRule,
    /// The damage marked on the permanent with the ability stays in cleanup steps (see
    /// CR 514.2).
    KeepsDamage,
    /// The permanents this is about untap during some other players' untap steps too (see
    /// CR 502.3). Asked of the permanents and emblems that say it as each untap step begins.
    UntapsInOthersStep,
    /// The triggered abilities of the permanents a filter accepts trigger an additional time
    /// (see [CR 603.2d]): "determine how many times it should trigger, then that ability
    /// triggers that many times." Asked of the permanents that say it as an ability triggers.
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    TriggersAgain,
    /// The controller of the permanent this is on may cast the cards it exiled (see
    /// [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
    /// player to cast it". Asked of the permanents that say it.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastExiledWithThis,
    /// The controller of the permanent this is on may play the exiled cards the rule's filter
    /// accepts, as lands or as spells. Asked of the permanents that say it.
    PlayFromExile,
    /// The creatures a filter accepts attack each combat if able, and attack a player other
    /// than the player this applies to if able (see [CR 508.1d]): "The active player checks
    /// each creature they control to see whether it's affected by any requirements". Only a
    /// resolving effect starts it, on that player, and the declaration of attackers finds
    /// the creatures ([`vellum_card::Governed::AttacksOthersIfAble`]).
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    AttacksOthers,
    /// The creatures a filter accepts station permanents using their toughness rather than their
    /// power (see CR 702.184c), or a creature does as though its power were greater
    /// ([`vellum_card::Governed::StationsWithPowerTimes`]). Asked of the permanents that say it as a station ability
    /// resolves.
    StationsWith,
    /// The players this applies to may cast the cards in their graveyard that the rule's filter
    /// accepts (see [CR 601.3]): "A player can begin to cast a spell only if a rule or effect
    /// allows that player to cast it".
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastFromGraveyard,
    /// The cards in some players' graveyards have a keyword that names another way to pay for them,
    /// and those players may cast them from there for that keyword's costs alone
    /// ([`vellum_card::Governed::GraveyardKeyed`]). Asked only in the keyword's own window, as
    /// sneak's in its caster's declare blockers step (see CR 702.190a).
    GraveyardKeyed,
    /// The creature with the ability saddles Mounts and crews Vehicles with an amount other than
    /// its power (see CR 702.122a). Asked of each creature as a saddle or a crew cost counts it.
    CrewsWith,
    /// The permanent with the ability, or each that its filter accepts, can't be sacrificed (see
    /// CR 101.2). Asked of a permanent wherever one is offered or taken for a sacrifice.
    CantBeSacrificed,
    /// The Aura with the ability has umbra armor (see CR 702.89a): it is destroyed in place of
    /// the permanent it enchants. Asked of each Aura attached to a permanent about to be
    /// destroyed.
    UmbraArmor,
    /// Some players untap no more than a number of the permanents a filter accepts during their
    /// untap steps (see CR 502.3). Asked of the permanents that say it as an untap step begins.
    UntapLimit,
    /// What the permanent with the ability is attached to, or each permanent a filter accepts,
    /// can't be turned face up (see CR 101.2). Asked of a face-down permanent wherever the special
    /// action is offered or an effect would turn it up.
    CantTurnFaceUp,
    /// The permanents a filter accepts can be the targets of the spells and abilities of the
    /// controller of the permanent that says it, as though they didn't have hexproof (see
    /// CR 702.11b). Asked of the permanents that say it as a hexproof permanent is refused as
    /// a target.
    IgnoresHexproof,
    /// The ward abilities of the permanents a filter accepts don't trigger (see CR 702.21a).
    /// Asked of the permanents that say it as a ward ability would trigger.
    WardNeverTriggers,
    /// The permanent this is on can be the target of one player's spells and abilities as though it
    /// didn't have shroud (see CR 702.18a). Only a resolving effect starts it, with that player's
    /// seat as its number ([`crate::state::Continuous::RuleBy`]).
    IgnoresShroud,
    /// No Aura can be attached to the permanents a filter accepts (see CR 303.4), but one that is
    /// stays. Only a static ability makes it.
    CantBeEnchanted,
    /// The players this applies to can't gain control of the permanents a filter accepts (see CR
    /// 101.2). Only a static ability makes it.
    CantGainControl,
    /// The creature this is about blocks if able, whatever it blocks (see [CR 509.1c]): "The
    /// defending player checks each creature they control to see whether it's affected by any
    /// requirements (effects that say a creature must block, or that it must block if some
    /// condition is met)."
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    BlocksAnyIfAble,
    /// The permanents a filter accepts cause no ability to trigger by entering the battlefield
    /// (see [CR 603.6a]): "Each time an event puts one or more permanents onto the battlefield,
    /// all permanents on the battlefield (including the newcomers) are checked for any
    /// enters-the-battlefield triggers that match the event." Asked of the permanents that say it
    /// as an ability would trigger.
    ///
    /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
    EnteringCausesNoTriggers,
    /// "Creatures dying don't cause abilities to trigger."
    DyingCausesNoTriggers,
    /// The planeswalker with the ability can't be attacked (see [CR 508.1c]): "The active player
    /// checks each creature they control to see whether it's affected by any restrictions
    /// (effects that say a creature can't attack, or that it can't attack unless some condition
    /// is met)." Asked of each planeswalker the declared attackers could attack.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CantBeAttacked,
    /// No player can activate an activated ability, mana abilities among them, of the permanent
    /// this is on (see [CR 602.5]): "A player can't begin to activate an ability that's prohibited
    /// from being activated." Only a resolving effect starts it, on each permanent it names, so
    /// it reads nothing of the permanent that made it, as [`RuleKind::CantActivateMana`] does.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateOn,
    /// The players this applies to exile cards from the top of their library instead of paying
    /// life, a replacement effect (see [CR 614.1a]): "Effects that use the word "instead" are
    /// replacement effects." Asked as life is paid.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    PayLife,
    /// The creature this is about can't become suspected (see CR 101.2). Asked of each creature an
    /// instruction would suspect, of its own abilities and those of what is attached to it.
    CantBecomeSuspected,
    /// The creature this is about can't crew Vehicles (see CR 101.2). Asked of each creature that could
    /// be tapped for a crew cost, of its own abilities and those of what is attached to it.
    CantCrew,
    /// The permanent this is about can't transform (see CR 101.2). Asked of each permanent an
    /// instruction, or a daybound or nightbound ability, would transform, of its own abilities, those
    /// of what is attached to it, and those of the permanents whose filter accepts it.
    CantTransform,
    /// No creature can attack the players this applies to, nor a planeswalker they control where
    /// the rule change says so ([`vellum_card::Governed::BeAttackedWithPlaneswalkers`], see
    /// [CR 508.1c]): "The active player checks each creature they control to see whether it's
    /// affected by any restrictions". Only a resolving effect starts it, on the player it
    /// protects, and the declaration of attackers asks it of each player who could be attacked.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    PlayerCantBeAttacked,
    /// The affected player may activate equip abilities any time they could cast an instant
    /// (see CR 702.6a, whose "Activate only as a sorcery" it lifts).
    EquipAsInstant,
    /// The affected player pays {0} for the first equip ability they activate during each of
    /// their turns, or during each turn ([`vellum_card::EquipRule`], see [CR 118.9]): "An alternative cost is a cost listed in a spell's text, or
    /// applied to it from another effect, that its controller may pay rather than paying the
    /// spell's mana cost."
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    FirstEquipIsFree,
    /// The permanents one filter accepts cause no ability of the permanents another accepts to
    /// trigger by entering the battlefield (see CR 603.6a). Asked as
    /// [`RuleKind::EnteringCausesNoTriggers`] is.
    EnteringCausesNoTriggersOf,
    /// The controller of the permanent that says it may activate the abilities of some creatures as
    /// though they had haste (see CR 302.6). Asked of a creature that summoning sickness would
    /// keep from paying {T} or {Q}.
    ActivatesAsThoughHasty,
    /// Activated abilities with {T} in their costs of some permanents can't be activated (see
    /// CR 602.5), mana abilities among them. Asked of a permanent that would pay {T}.
    CantActivateWithTap,
    /// No more than a number of creatures can attack the planeswalker with the ability each combat
    /// (see CR 508.1c). Asked of each planeswalker the declared attackers could attack.
    AttackersLimited,
    /// Two loyalty abilities of the permanent this is on may be activated this turn (see
    /// CR 606.3). Only a resolving effect starts it.
    ActivatesLoyaltyTwice,
    /// The players this applies to can't get counters of a kind, or any (see CR 122.1). Asked as an effect
    /// or damage would give them some.
    CantGetCounters,
    /// The permanents a filter accepts, or the permanent that says it, can't have counters of a
    /// kind put on them (see CR 122.1, see CR 122.6). Asked when counters are put on a permanent or
    /// it enters with them.
    PermanentCantGetCounters,
    /// The permanent this is on can't have a counter of any kind put on it (see CR 122.1). Only a
    /// resolving effect starts it. Asked where [`RuleKind::PermanentCantGetCounters`] is, except as
    /// a permanent enters, since a new object has no such effect on it (see CR 400.7).
    PermanentCantGetAnyCounters,
    /// Counters of a kind can't be removed from matching permanents (see CR 122.1). Asked when
    /// counters are removed by costs, effects, or stun counter replacement.
    CantRemoveCounters,
    /// The permanent this is on doesn't phase in (see CR 502.1), where a resolving effect started
    /// it, or no permanent does, where a static ability says it. The untap step asks it of the
    /// phased-out permanents.
    CantPhaseIn,
    /// The permanent this is on doesn't phase out (see CR 702.26a), whether its own phasing or an
    /// effect would have it do so. Only a resolving effect starts it. Asked of the permanents that
    /// are about to phase out.
    CantPhaseOut,
    /// Permanents that can't become untapped.
    CantUntap,
    /// The controller of the permanent that says it may pay 2 life as they cast some spells, which
    /// then cost one symbol of a color less (see CR 118.8). Asked as those spells are cast, once for
    /// each permanent that says it.
    LifeForLess,
    /// The players this applies to can't pay life to cast spells or to activate abilities that
    /// aren't mana abilities (see CR 118.3). Asked as a cost that takes life is checked.
    CantPayLifeToCast,
    /// The players can't pay life or sacrifice nonlands for spells or abilities, including
    /// mana abilities (see CR 118.3). Other payments are unaffected.
    ForbidManaLifeAndNonlandSacrifice,
    /// The mana abilities of the permanent with the ability take more life (see CR 601.2f). Asked
    /// as the mana that a player can make is found, and as one of those abilities is paid for.
    ManaAbilitiesCostLife,
    /// The creatures a filter accepts attack, each combat if able, the player who controls the
    /// permanent that the one with the ability is attached to (see CR 508.1d). Only a static
    /// ability makes it, and the declaration of attackers reads the permanents that say it. So too
    /// the creature with the ability attacks an opponent with the most life
    /// ([`vellum_card::Governed::AttackHighestLifeOpponent`]).
    AttacksHostsController,
    /// The controller of what says this draws a card during some other players' draw steps, right
    /// after them (see CR 504.1). Asked of the permanents and emblems that say it as each draw step
    /// begins.
    DrawsInOthersStep,
    /// The players this applies to can't choose cards in graveyards as the targets of their spells
    /// and abilities (see [CR 101.2]): "the "can't" effect takes precedence." Asked as the
    /// candidates in a graveyard are listed, and again as the target is checked on resolution.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    CantTargetGraveyardCards,
    /// Spells and activated abilities that the players this applies to control can't target
    /// players or permanents (see CR 115.1, see CR 101.2). Asked as targets are chosen, changed or
    /// checked.
    CantTargetWithSpellsOrActivated,
    /// Some players may tap lands they don't control for mana, which only casts spells (see CR 106.12).
    /// Asked as the mana abilities a player may activate at priority are listed.
    TapsOthersLands,
    /// Some players can't venture into the dungeon more than a number of times each turn (see
    /// CR 701.49). Asked as an instruction would have a player venture.
    VentureCap,
    /// The loyalty abilities the players this applies to activate cost more or fewer loyalty
    /// counters (see CR 606.4). Asked of each permanent that says it, since two of them add up, as
    /// a loyalty ability is offered and as it is paid for.
    LoyaltyCost,
    /// The damage that is lethal to the creatures a filter accepts is their power, not toughness, or
    /// that to the creature with the ability must be of one source (see CR 704.5g). Asked of the
    /// permanents that say it, wherever damage is compared with what is lethal.
    LethalDamage,
    /// The planeswalkers a filter accepts aren't put into graveyards for having 0 loyalty (see CR
    /// 704.5i). Asked of the permanents that say it, once such a planeswalker is found.
    SurvivesZeroLoyalty,
    /// Each boast ability of the creatures a filter accepts may be activated twice, rather than
    /// once, during a turn of the player whose permanent says it (see CR 702.142a). Asked of a
    /// boast ability that was activated this turn already.
    BoastsTwice,
    /// The creature with this ability, the creature its source is attached to or the creatures a
    /// filter accepts can block more attackers (see CR 509.1a). Count each ability separately as blockers are declared.
    BlockAdditional,
    /// A player's devotion to each color and each combination of colors is increased by a number
    /// (see CR 700.5). Asked inside devotion calculations only.
    ExtraDevotion,
    /// Spells and abilities controlled by affected players can't cause their controller to search
    /// their library (see CR 701.23, see CR 101.2). Asked inside library search.
    CantSearchLibraryByOpponents,
    /// The players this applies to can't search libraries (see CR 701.23, see CR 101.2), whoever
    /// controls the spell or ability that tells them to. Asked of the permanents that say it, as a
    /// player would search, since a player may ignore one of them ([`RuleKind::Ignored`]), and of
    /// the resolved effects that do.
    CantSearchLibraries,
    /// Control each affected player only while they search their library (see CR 724.2,
    /// see CR 724.4, see CR 724.5). Exile each card they find and give this effect's
    /// controller permission to play it for as long as it remains exiled with flexible color (see
    /// CR 701.23a, see CR 400.7).
    ControlSearchAndExileFound,
    /// The players this applies to can't cycle cards (see CR 702.29a, see CR 101.2).
    CantCycleCards,
    /// The players this applies to may pay {0} rather than the echo cost of a permanent they
    /// control (see CR 118.9). Asked as an echo ability resolves.
    EchoCostZero,
    /// The players this applies to may, or must, vote an additional time while voting (see
    /// CR 701.38d). Only a static ability makes it. Asked as the players vote
    /// ([`crate::State::extra_votes`]).
    ExtraVotes,
    /// The players this applies to may put a land card that their cascade exiled onto the
    /// battlefield (see CR 702.85a). Asked as a cascade ability resolves.
    LandDuringCascade,
    /// A player ignores the effect of the static ability of the permanent this is on (see
    /// [CR 116.2d]): "Some effects from static abilities allow a player to take an action to ignore
    /// the effect from that ability for a duration." Only a resolving effect starts it, with the
    /// seat of that player as its number ([`crate::state::Continuous::RuleBy`]).
    ///
    /// [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d
    Ignored,
    /// Spells and abilities controlled by an opponent of an affected player can't cause that
    /// player to discard cards or sacrifice permanents (see CR 701.9, see CR 701.21, see CR 101.2).
    CantCauseDiscardOrSacrifice,
    /// Matching battlefield permanents and graveyard cards can't be the targets of spells or
    /// abilities, or of abilities alone, that some players control (see CR 115.1, see CR 101.2).
    /// Asked of the permanents that say it, as targets are chosen, changed or checked.
    CantBeTargeted,
    /// Opponents and permanents opponents control with hexproof can be targeted by spells and
    /// abilities controlled by the affected player as though they didn't have hexproof
    /// (see CR 702.11).
    IgnoresOpponentHexproof,
    /// Each opponent of the player whose permanent says it must attack with at least one creature
    /// each combat if able: that player or a planeswalker they control, or anything (see CR 508.1d).
    /// Only a static ability makes it. The declaration of attackers reads the permanents that say it.
    MustAttackYouOrPlaneswalkers,
    /// The players this applies to can't activate the loyalty abilities of permanents with some card
    /// types (see [CR 602.5]): "A player can't begin to activate an ability that's prohibited from
    /// being activated." Asked as a loyalty ability is offered.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateLoyalty,
    /// One creature of a specified set must block the attacker if able (see CR 509.1c).
    RequireBlock,
    /// Another player declares the blockers of the players this applies to (see [CR 509.1a]):
    /// "The defending player chooses which creatures they control, if any, will block." Only a
    /// resolving effect starts it, with the seat of the player who chooses as its number
    /// ([`crate::state::Continuous::RuleBy`]).
    ///
    /// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
    ChooseBlocks,
    /// The players this applies to put blockers into random piles instead of declaring them.
    BlocksByRandomPiles,
    /// The creature this is about attacks one planeswalker or battle if able (see [CR 508.1d]): "The
    /// active player checks each creature they control to see whether it's affected by any
    /// requirements". Only a resolving effect starts it, about the creature and the permanent
    /// together ([`crate::state::Continuous::RuleWith`]).
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    AttacksPermanent,
    /// The creature with this ability, or each creature a filter accepts, can't attack unless its
    /// controller pays a cost that is not mana (see CR 508.1h). Only a static ability makes it. Asked of each creature as attackers
    /// are declared, and of the attackers once they are chosen.
    AttackCostPart,
    /// The permanent this is on can't be regenerated (see CR 701.19c): no regeneration shield
    /// on it is applied. A resolving effect starts it on a permanent, or a static ability says it of
    /// the permanents a filter accepts, which is read as a shield would be applied.
    CantBeRegenerated,
    /// Damage to the permanent this is on can't be prevented or dealt instead to another permanent or
    /// player (see CR 614.9, see CR 615.12). Only a resolving effect starts it.
    DamageStaysOn,
    /// The Equipment with this ability can be attached only to the creatures a filter accepts (see
    /// CR 701.3b). Only a static ability makes it. Asked as the Equipment would be attached to
    /// something, and by the state-based actions while it is (see CR 704.5n).
    AttachesOnlyTo,
    /// No Equipment can be attached to the creature with this ability (see CR 701.3b). Only a
    /// static ability makes it. Asked as an Equipment would be attached to it, and by the
    /// state-based actions while one is (see CR 704.5n).
    CantBeEquipped,
    /// No Aura can enchant the permanent with this ability (see CR 303.4). Only a static ability
    /// makes it. Asked as an Aura would be attached to it, and by the state-based actions while one
    /// is (see CR 704.5m), where [`RuleKind::CantBeEnchanted`] leaves an attached Aura.
    TakesNoAura,
    /// No Aura but the one with this ability can enchant what that one enchants (see CR 303.4).
    /// Only a static ability makes it. Asked as another Aura would be attached to that permanent,
    /// and by the state-based actions while one is (see CR 704.5m).
    CantBeEnchantedByOthers,
    /// The permanent this is about can't be returned to a hand to pay a beam me up cost (see CR
    /// 702.196b). Only a static ability makes it. Asked of each creature that could pay one, of its
    /// own abilities and those of what is attached to it.
    CantBeBeamedUp,
    /// The permanent this is about can't have more than some number of counters of a kind (see CR
    /// 704.5r). Only its own static ability makes it. Asked as counters are put on it, and by the
    /// state-based actions.
    CountersAtMost,
    /// The players this applies to may activate a loyalty ability of each planeswalker they control
    /// more times this turn (see CR 606.3). Each effect or permanent that makes one adds its number.
    /// Asked only of a planeswalker that had a loyalty ability activated this turn.
    ExtraLoyaltyActivations,
    /// Power-up abilities that may be activated more often.
    ExtraPowerUpActivations,
    /// Power-up abilities that can't be activated.
    CantActivatePowerUp,
    /// The creature this is about can block some attackers as though it had reach (see CR 609.4).
    /// Only a static ability makes it. Asked of a blocker without flying or reach for an attacker
    /// with flying.
    ReachAgainst,
    /// The creature this is about can block creatures with shadow as though they didn't have shadow
    /// (see CR 609.4). Only a static ability makes it. Asked of a blocker for an attacker with
    /// shadow.
    BlocksShadow,
    /// The creature this is about can block while tapped, as though it were untapped (see CR
    /// 509.1a). Only a static ability makes it.
    BlockThoughTapped,
    /// The controller of the permanent with this ability may look at face-down cards exiled with
    /// it (see CR 406.3 and see CR 607.2a). A player who was once allowed to look keeps that
    /// permission while the card stays exiled.
    LookAtExiledWithThis,
    /// Some players can't activate any activated ability of any source in any zone, loyalty
    /// abilities among them, and mana abilities too unless the change leaves them (see [CR 602.5]): "A player can't begin to activate an
    /// ability that's prohibited from being activated." A special action is no activated ability
    /// (see CR 116.2), so it stays allowed. It reads nothing of what made it, so a resolved effect
    /// may start it.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateAny,
    /// The players this applies to may play the cards in one opponent's hand (see CR 601.3). Only a
    /// resolved effect starts it, with that opponent's seat as its number
    /// ([`crate::state::Continuous::RuleBy`]).
    PlayFromHandOf,
    /// The players this applies to may play the cards in other players' graveyards as though those
    /// were in their own (see CR 609.4). Asked of each permission to play a card from a graveyard.
    PlaysOtherGraveyards,
    /// The players this applies to can't play lands with the card name chosen as a resolved effect
    /// began (see CR 101.2), which is its number ([`crate::state::Continuous::RuleBy`]). Asked of
    /// each land that something lets them play.
    CantPlayLandsNamed,
    /// Once one creature of an opponent of the player whose permanent says it is declared as an
    /// attacker, every creature of that opponent attacks if able (see CR 508.1d). Only a static
    /// ability makes it, and the declaration of attackers reads the permanents that say it.
    AllAttackIfAnyDoes,
    /// Once the creature with this ability is declared as an attacker, every creature of its
    /// controller attacks if able (see CR 508.1d). Only a static ability makes it.
    AllAttackIfThisDoes,
    /// The creature this is about can block creatures with landwalk as though they didn't have it
    /// (see CR 702.14c, see CR 609.4). Only a static ability makes it. Asked of a blocker for an
    /// attacker with landwalk.
    BlocksDespiteLandwalk,
    /// Creatures can be blocked as though they didn't have some landwalk keywords (see CR 702.14c,
    /// see CR 609.4). Only a static ability makes it. Asked of the permanents that say it, for an
    /// attacker with landwalk.
    LandwalkIgnored,
    /// Another player chooses which creatures of the players this applies to are declared as
    /// attackers (see [CR 508.1a]): "The active player chooses which creatures that they control, if
    /// any, will attack." Only a resolving effect starts it, with the seat of the player who chooses
    /// as its number ([`crate::state::Continuous::RuleBy`]).
    ///
    /// [CR 508.1a]: https://yawgatog.com/resources/magic-rules/#R5081a
    ChooseAttackers,
    /// Some players untap only the permanents of a card type they choose during each of their untap
    /// steps (see CR 502.3). Asked of the permanents that say it as an untap step begins.
    UntapsOneType,
    /// The kind of spell that a mark on a player is about, which permits nothing: "The next
    /// creature spell you cast this turn can't be countered."
    CastMarked,
    /// A creature in a sector can be blocked only by creatures in the same sector (see CR 509.1b, see
    /// CR 702.158e). Asked of each attacker with a sector as blockers are declared.
    BlocksSameSector,
    /// Attacking doesn't cause the creatures a filter accepts to tap while the permanent this is on
    /// is untapped ([`vellum_card::Governed::AttackingDoesntTap`], see CR 508.1f). Only a resolving
    /// effect starts it, with the seat of its controller as its number. Asked once as attackers are
    /// declared, before they tap.
    AttackingDoesntTap,
    /// Only so many creatures can attack the controller of the permanent that says it each combat
    /// ([`vellum_card::Governed::AttackLimitAgainst`], see CR 508.1c). Only a static ability makes
    /// it. Asked of the permanents that say it as attackers are declared.
    PlayerAttackersLimited,
    /// Each creature that a filter accepts must block the attacker this is about if able (see
    /// CR 509.1c). Only a static ability of the attacker, or of what is attached to it, makes it. Asked
    /// of each attacker as blockers are declared.
    MustBlockBy,
    /// Once another creature is declared as an attacker, the creature this is about attacks if able
    /// (see CR 508.1d). Only a static ability of the creature, or of what is attached to it, makes it.
    AttacksIfOthersAttack,
    /// The player this applies to chooses the result of every vote (see CR 701.38a). Only a resolving
    /// effect starts it. Asked as the players vote ([`crate::State::chooser_of_votes`]).
    ChoosesVotes,
    /// Some creatures can't block the attackers a filter accepts unless their controller pays a cost
    /// for each of them ([`vellum_card::Governed::BlockCostAgainst`], see CR 509.1d). Only a static
    /// ability makes it. Asked of the permanents that say it as blockers are declared.
    BlockCostAgainst,
    /// The activated abilities of some permanents, or some spells, have one more part in their cost,
    /// permanents that are sacrificed (see CR 601.2f). Only a static ability makes it. Asked of the permanents that
    /// say it as an ability or spell is offered and as its cost is found.
    AbilityCostPart,
    /// Triggered abilities the player this applies to controls can't cause them to sacrifice or
    /// exile creature tokens they control (see CR 101.2). Only a static ability makes it. Asked as
    /// a triggered ability sacrifices or exiles, or offers to.
    ProtectsTokensFromOwnTriggers,
    /// A player may pay a cost to end the effect on the permanent this is on that began with it (see
    /// CR 116.2c). Only a resolving effect starts it, with the seat of that player as its number
    /// ([`crate::State::let_latest_be_ended`]).
    EndedFor,
    /// Some players must choose at least one of the permanents a filter accepts as they choose the
    /// targets of a spell or activated ability (see CR 601.2c). Only a static ability makes it.
    /// Asked of the permanents that say it as each target is chosen.
    MustTarget,
    /// The sources of damage a filter accepts are colorless for whatever asks the color of a source
    /// of damage (see CR 105.2). Only a static ability makes it. Asked of the permanents that say it.
    DamageSourceIsColorless,
}
