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
pub(in crate::table) use facts::{counted_casts, entered_filters, history_filters, tallies_read};
mod game;
mod given_costs;
mod keywords;
mod rule_facts;
use game::mana_change_capabilities;
pub(in crate::table) use game::{
    before_state_actions, bottoms_spells, granted_trigger, life_gain_rules, merged_listen_away,
    target_prices,
};
mod set;
mod targets;
mod turn_facts;
pub use set::Capabilities;
vellum_card::bit_kinds! {
    /// Something a game's cards may make the stores keep (architecture §6.4, the crate's
    /// contract, "Stores"), found once per game from every face of every card it can contain.
    /// What no card of a game can need is not kept in it and costs it one AND.
    ///
    /// The kinds of continuous effect have no bit here: the Effects store knows exactly which are
    /// live ([`crate::effects`]), which a table could only bound, since a Rust body is opaque to
    /// it. These are what no live entry can say: whether to keep a count nothing has yet read.
    /// Whether a static ability changes a rule for players is no capability of the game either: it
    /// is a bit of each card's replacement mask ([`crate::event::Replaces::PLAYER_RULE_CHANGE`]),
    /// which says it of the permanents on the battlefield now.
    ///
    /// Each variant states its number, which is its bit in a [`Capabilities`], so its place in the
    /// list moves no other. A new capability takes the number after the highest one here, wherever
    /// it is written. Never change or reuse a number: two variants with one number do not compile,
    /// so when another change has taken yours, take the next. A rebase does that by itself
    /// (`tools/src/vellum_tools/capability_merge.py`), so write a new one's number nowhere else.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum Capability {
        /// A card reads whether a permanent entered the battlefield this turn, so that is tracked.
        EnteredThisTurn = 0,
        /// A card has a loyalty ability, so each permanent's use of one is tracked (see CR 606.3).
        LoyaltyActivated = 1,
        /// A card reads how many spells a player cast this turn ([`Amount::SpellsCast`]).
        SpellsCast = 2,
        /// A card reads how many cards a player drew this turn ([`Amount::CardsDrawn`]).
        CardsDrawn = 3,
        /// A card asks whether a player has drawn the first card of their draw step this turn
        /// ([`Condition::DrewInDrawStep`]), or triggers on or replaces every draw but that one
        /// ([`Draws::ExceptFirstInDrawStep`]). Count each card drawn in a player's own draw step.
        DrewInDrawStep = 4,
        /// A card grants another permanent an ability, so the abilities an object has
        /// ([`crate::State::abilities`]) include those its layer results say it was granted.
        Grants = 5,
        /// A card grants another permanent a static ability with a continuous effect, so the
        /// layers may find an ability in layer 6 whose effect belongs to an earlier layer, and
        /// run once more with it present (`vellum_rules`' `layers`).
        GrantsLayerEffect = 6,
        /// A card's static ability reads as the layers apply something no layer writes
        /// ([`Inputs`]), so the recompute finds what the permanents on the battlefield read.
        LayerInputs = 7,
        /// A card has dredge ([`vellum_card::Replacement::dredge`]), so a draw looks in a graveyard.
        Dredge = 8,
        /// A card chooses a value as it enters ([`vellum_card::Replacement::choose_as_enters`]),
        /// may enter as a copy of a permanent it chooses
        /// ([`vellum_card::Replacement::enter_as_copy`]), enters only if its controller pays a cost
        /// ([`vellum_card::Replacement::enters_unless`]), or is an Aura, which chooses what it
        /// enchants as it enters other than as a resolving Aura spell (see CR 303.4f): a choice
        /// that may come up wherever a permanent enters, so every resolution runs where it can
        /// pause for it (`vellum_rules`' `resolve`).
        ChoosesAsEnters = 9,
        /// A card's static ability affects objects in every zone
        /// ([`vellum_card::Objects::Everywhere`]), so the recompute lists such effects for the
        /// reads of characteristics off the battlefield ([`crate::query::zone_characteristics`]).
        ReachesElsewhere = 10,
        /// A card has a mana ability whose mana is restricted ([`vellum_card::Ability::spend`]),
        /// so pools may hold mana that remembers ([`crate::mana_memory`]) and the mana solver
        /// looks for it.
        RemembersMana = 11,
        /// A card asks what made the mana spent to cast it ([`Amount::ManaSpentFrom`]), or which
        /// spells were cast with the mana it made ([`vellum_card::Rider::WheneverCast`]), so the
        /// mana of such a permanent is marked ([`crate::mana_memory::marks`]).
        MarksMana = 195,
        /// A card has a characteristic-defining ability that defines its power, its toughness or
        /// both ([`vellum_card::Modification::DefinePt`]), which
        /// works in every zone, so a read of the power of an object off the battlefield looks for
        /// one ([`crate::query::defined_power`]).
        DefinesPt = 12,
        /// A card has delve, convoke or improvise ([`vellum_card::Keywords::DELVE`],
        /// [`vellum_card::Keywords::CONVOKE`], [`vellum_card::Keywords::IMPROVISE`]), so paying a
        /// spell's mana looks for objects to pay with instead (cards in its caster's graveyard,
        /// creatures or artifacts they control), and whether a spell is castable counts them. So has
        /// a card whose cost exiles objects that its permanent refers to as "exiled with" it
        /// ([`vellum_card::Face::links_exiled_cost`]).
        PaysWithObjects = 13,
        /// A card's copy exception gives a triggered ability ([`vellum_card::CopyChange::Has`]),
        /// which a permanent whose copiable values carry the exception has on no face of its
        /// definition, so trigger matching looks at the exceptions of copies (`vellum_rules`'
        /// `trigger`).
        GivesTriggers = 14,
        /// A card lends a permanent the triggered abilities of other cards
        /// ([`vellum_card::Lends::ActivatedAndTriggered`]). Trigger matching then reads the lent
        /// rows of the table of grants too, for every kind of event a card of the game listens to
        /// ([`super::GameTable::listens_granted`]), since any card may lend.
        LendsTriggers = 158,
        /// An ability copies its spell ([`Effect::CopySpell`] of [`Objects::This`]) or reads its
        /// mana value from the stack. A spell that leaves while such an ability waits or is on the
        /// stack keeps the information the ability uses ([`crate::last_known::DepartedSpell`]).
        ReadsDepartedSpell = 15,
        /// A card has mutate ([`vellum_card::CastingOption::Mutate`]), so a permanent may be made
        /// of several cards, and has the abilities of the faces of the cards under its top one
        /// ([`crate::query::Copiable::merged_faces`]), whose triggered abilities trigger matching
        /// looks for apart (`vellum_rules`' `trigger`).
        Merges = 16,
        /// A card has a mana ability activated only as an instant
        /// ([`crate::table::is_instant_mana`]), so a priority decision looks for one to offer on
        /// its own.
        InstantMana = 17,
        /// A card has an activated ability that works in a graveyard or in exile, or gives an
        /// emblem with one, so priority decisions also look in those zones and at emblems.
        ActivatesFromGraveyardOrExile = 18,
        /// A card can change the sequence of steps or phases in a turn.
        TurnStructure = 19,
        /// A mana ability can ask a question while a spell's costs are paid. Resolutions run
        /// on a copy so that such a question can pause from inside a payment.
        ManaAbilityChoices = 20,
        /// A card can be cast face down for morph.
        Morph = 21,
        /// The game may have a Saga or an ability with a chapter symbol.
        Saga = 22,
        /// An Aura may be attached to a player.
        PlayerAttachments = 23,
        /// An Equipment or a player attachment can become unattached, or a Role can be put into
        /// the graveyard by a later Role of the same player on the same permanent.
        AttachmentStateChecks = 24,
        /// A split card, a self-static ability, an effect on a spell or a copy exception that adds
        /// card types can change characteristics off the battlefield.
        /// Keep this at the bit the zone queries used for split cards so their masks stay the same.
        OtherZoneCharacteristics = 25,
        /// A card is split ([`Capability::Split`]) or has mutate ([`Capability::Merges`]), so an
        /// object may have the abilities of a face besides its face up, which
        /// [`crate::State::abilities`] looks up out of line. It is one bit so that making that
        /// iterator, which every game does often, tests one bit: two bits that are not adjacent
        /// take one more instruction on ARM64.
        OtherFaceAbilities = 26,
        /// A card has two halves with combined characteristics off the stack.
        Split = 27,
        /// A spell can require tapping or moving a permanent as part of its casting cost.
        UsesPermanentToCast = 28,
        /// A card can be cast from its owner's library while they search it.
        CastWhileSearching = 29,
        /// A cast trigger reads the card types, colors or mana spent of the spell that caused
        /// it to trigger.
        ReadsDepartedTriggeringSpell = 30,
        /// A card has banding or "bands with other", so combat can declare attacking bands and
        /// change who assigns damage.
        Banding = 31,
        /// A permanent can enter prepared and make a spell copy in exile.
        Preparation = 32,
        /// A card reads whether a permanent was declared as an attacker this turn.
        AttackedThisTurn = 33,
        /// A card asks whether a permanent or spell was cast ([`Condition::Cast`], [`Filter::WasCast`]),
        /// so a permanent that was, or a copy, remembers it ([`crate::Memo::Cast`]).
        RemembersCast = 34,
        /// A target filter compares with its source's power, or an effect reads its source's
        /// power, toughness or counters, or a replacement of damage applies to the damage of some
        /// sources ([`vellum_card::DamageMatch`]). An unresolved ability keeps those values if its source
        /// leaves.
        ReadsSourceStats = 35,
        /// An activated ability's effect reads the mana spent on its X
        /// ([`Effect::MayCast`] with `within_x`), so paying an ability's cost records it on the
        /// ability's stack entry ([`crate::state::SpentMana`]).
        SpentOnX = 36,
        /// A card has a companion ability ([`vellum_card::Ability::companion`]), so the game asks
        /// before the mulligans whether a player reveals a companion, and offers a revealed
        /// companion's special action at priority.
        Companion = 37,
        /// A card lets its controller cast a spell from their graveyard once each turn
        /// ([`vellum_card::Ability::cast_from_graveyard_each_turn`]), so priority decisions look in
        /// graveyards for spells it permits and the permanents remember using it.
        CastsFromGraveyard = 38,
        /// A card chooses a value as it enters ([`vellum_card::Replacement::choose_as_enters`]),
        /// may enter as a copy of a permanent it chooses
        /// ([`vellum_card::Replacement::enter_as_copy`]) or enters only if its controller pays a
        /// cost ([`vellum_card::Replacement::enters_unless`]). A permanent spell whose face has
        /// such a replacement then asks as it resolves, so `vellum_rules`' `resolve` reads the face
        /// of each resolving permanent spell, and runs those that ask where they can pause. An Aura
        /// alone sets [`Capability::ChoosesAsEnters`] but not this one: a resolving Aura spell
        /// chooses nothing (see CR 303.4f), so only a body that puts a permanent onto the
        /// battlefield may ask.
        ChoosesAsSpellResolves = 39,
        /// A mana ability sacrifices its source without {T}, or a face has both a mana ability
        /// that sacrifices it and one that taps it. The mana solver checks which costs the
        /// permanent can pay now and plans either activation when both are available.
        SacrificeAlternative = 40,
        /// A card asks whether a player declared an attacker this turn
        /// ([`Condition::AttackedThisTurn`]), so each attacker declared is counted for its player.
        AttackersDeclared = 41,
        /// A card has a static ability that changes control ([`Modification::Control`]), as
        /// Control Magic's "You control enchanted creature", so the permanents whose controller
        /// the layers change are found at each state-based action check
        /// ([`crate::State::note_control_changes`]).
        StaticControl = 42,
        /// A card has a priced mana ability ([`crate::table::is_priced`]): one whose cost has mana
        /// or a part that chooses what pays it. The mana solver plans such abilities in sequence,
        /// each paying its price from the mana in the pool as it then stands, on a path of its own
        /// (`vellum_rules`' `mana::rich`).
        PricedMana = 43,
        /// A card changes what a source makes, or has a mana ability whose product one
        /// [`vellum_card::ManaSet`] cannot say: several terms, as "Add {W}{U}.", or an amount that
        /// counts, as "Add {B} for each Swamp you control." ([`vellum_card::Ability::product`]).
        /// The mana solver then plans with what each source makes on the same path as for
        /// [`Capability::PricedMana`].
        ManaChanges = 44,
        /// A card has a state trigger (see CR 603.8) that may begin to hold with nothing that
        /// marks the layer results stale: its condition is not [`crate::static_ability::watched`],
        /// it has an intervening "if" or a designation its condition does not say, or a card
        /// grants it. `vellum_rules`' `match_states` then reads every state trigger at every
        /// state-based check, rather than only after the layer results were stored.
        UnwatchedStateTrigger = 45,
        /// A card has a combat requirement or restriction, or a cost to attack
        /// ([`crate::rule_changes::RuleKind::is_combat`]), as "All creatures able to block this
        /// creature do so." is, so the declarations of attackers and blockers ask which are in
        /// force (`vellum_rules`' `combat_rules_on` and `combat_rules_for`). Menace and the
        /// keywords in [`vellum_card::Keywords::DECLARATION_RULES`] (defender, fear, intimidate,
        /// skulk, horsemanship) set it too, as a face has or grants them. Without it the
        /// declarations ask nothing more than this one test (see CR 508.1d, see CR 509.1c).
        CombatRequirements = 46,
        /// A card grants another permanent a plain mana ability ([`crate::table::is_simple`]) or
        /// one whose mana is restricted ([`crate::table::is_restricted_grant`]), or
        /// lends it the activated abilities of other cards ([`vellum_card::Modification::Lend`]),
        /// which may be mana abilities, so the layers note when any such row of the table of
        /// grants is in effect for [`crate::State::makes_card_mana`].
        GrantsMana = 47,
        /// A card reads [`vellum_card::Objects::Convoked`], the creatures that convoked a spell
        /// (see CR 702.51a). Without it, tapping a creature for convoke writes no memo and
        /// resolving a spell re-points none.
        ReadsConvokers = 48,
        /// A paid casting option creates a delayed ability as its spell becomes a permanent.
        CastResolutionTriggers = 49,
        /// A card grants another permanent a triggered ability
        /// ([`crate::listener::granted_kind`]), so trigger matching also reads, for each
        /// permanent, the rows of the table of grants it has (`vellum_rules`' `trigger`), for the
        /// kinds those abilities listen to ([`super::GameTable::listens_granted`]).
        GrantsTriggers = 50,
        /// A card has a dies, leaves-the-battlefield or leaves-a-graveyard trigger, which is
        /// matched before the objects move (see CR 603.10a).
        LooksBackOnLeaving = 51,
        /// An ability can create a token copy of its own source, so a departing source
        /// keeps its copiable values while that ability is waiting or on the stack
        /// ([`crate::State::record_last_known`]).
        CopiesPermanentSource = 52,
        /// A face, token or ability can give an object deathtouch.
        Deathtouch = 53,
        /// A card can put a keyword counter on an object, so the layers apply its keyword.
        KeywordCounters = 54,
        /// A card gives, counts or spends a player's counters.
        PlayerCounters = 55,
        /// A spell has modes chosen as it is cast (see CR 601.2b).
        ModalSpells = 56,
        /// A face, token or ability can give a permanent shroud.
        Shroud = 57,
        /// An ability has a damage division that can require announcing shares.
        DividesDamage = 58,
        /// A "blocks" ability can trigger or banding can spread blocks after requirements.
        BlockDeclarationRules = 59,
        /// A card may cast itself from a graveyard, including with escape or flashback,
        /// so priority decisions look in graveyards for casts.
        GraveyardCasts = 60,
        /// A face or a copy exception gives an object a characteristic-defining color ability.
        DefinesColor = 61,
        /// A card has an ability that acts from an opening hand
        /// ([`vellum_card::Ability::opening_hand`], see CR 103.6), so the game asks each player
        /// about their opening hand before the first turn.
        OpeningHand = 62,
        /// A card reads which cards were drawn this turn, so a card is marked as it is drawn.
        DrawnMemo = 63,
        /// A card has miracle (see CR 702.94a), so a player's first draw of a turn asks whether
        /// to cast it.
        Miracle = 64,
        /// A card has a mana ability that works from its owner's hand, or one that reveals cards
        /// from a hand, so the mana solver looks in the payer's hand for sources, and a cost that
        /// discards pays its mana first.
        HandMana = 65,
        /// A card has Phyrexian mana in a cost, or lets a player pay life for the symbols of a
        /// color ([`vellum_card::Governed::LifeForMana`]), so casting asks how much is paid so.
        Phyrexian = 66,
        /// A card reads the number of colors of mana spent to cast its spell, so a spell
        /// remembers them.
        ColorsSpent = 67,
        /// A card has ninjutsu, or another ability that puts a card onto the battlefield attacking
        /// what the creature its cost returned was attacking, so paying that cost has the card
        /// remember what the creature attacked ([`crate::State::remember_cost_attacked`]).
        Ninjutsu = 68,
        /// A card can put a stun counter on a permanent, so untapping reads stun counters.
        Stun = 69,
        /// A face, token or ability can give a permanent hexproof, so targeting reads it.
        Hexproof = 70,
        /// A card reads the life a player lost this turn, so that count is tracked.
        LifeLost = 71,
        /// A card gives protection from something other than a color, such as from colored spells
        /// or from a player, so protection reads the permanent's printed face and the table of
        /// grants.
        ClassProtection = 72,
        /// A card can make a player the monarch, give them the initiative or make them venture,
        /// so the store of what is marked on a player is written.
        PlayerMarks = 73,
        /// A card can make a player venture into a dungeon, so the dungeon's rooms trigger and a
        /// finished dungeon is removed.
        Dungeons = 74,
        /// A card lets players cast spells for an alternative cost, such as nothing or life from the
        /// top of a library, by a rule or [`vellum_card::Effect::PermitCastFreeFor`], so casting
        /// offers that way.
        AlternativeCostRule = 75,
        /// A spell has a rule that reduces its own cost, such as affinity, so casting reads the
        /// spell's own face for it.
        SelfCostReduction = 76,
        /// A card creates an emblem with a static ability, so the layers and player rules read
        /// each player's emblems.
        EmblemStatics = 77,
        /// A card gives a player an emblem with an ability that triggers as a permanent leaves the
        /// battlefield, such as "whenever a creature dies", so a permanent that leaves is matched
        /// against each player's emblems.
        EmblemsLookBack = 169,
        /// A card says what happens "as this creature transforms into" one of its faces
        /// ([`vellum_card::Replaced::ThisTransforms`]), so a transform reads the face it turns up
        /// for it, and may ask what is chosen.
        ActsAsTransforms = 168,
        /// A spell's filter reads something of the source of the ability or rule it is part of,
        /// which its reader passes it: a cast trigger's spell compares its mana value with an
        /// amount ([`vellum_card::StatValue::Amount`]), as Chalice of the Void's "a spell with mana
        /// value equal to the number of charge counters on this artifact", so matching a cast reads
        /// that amount for the ability's source; or a spell's targets are compared with the source
        /// ([`vellum_card::Filter::Targets`]), as heroic's "a spell that targets this creature", so
        /// matching a cast, choosing a spell target and pricing a spell pass the source; or a target
        /// crewed or saddled the source ([`Capability::ReadsMountedBy`]).
        ManaValueAmount = 78,
        /// A triggered ability names the controller of the object it triggered on
        /// ([`vellum_card::Players::ControllerOf`] of [`vellum_card::Objects::TriggeredOn`]), as
        /// the monarch's "its controller becomes the monarch" does, or reads that object's power or
        /// toughness, as evolve's "if that creature's power is greater" does, so that object keeps
        /// its last-known information if it leaves the battlefield while the ability waits or is on
        /// the stack ([`crate::State::record_last_known`]).
        ReadsTriggeringController = 79,
        /// A filter compares names with another object's ([`vellum_card::Filter::SameNameAs`]) or
        /// with a chosen name ([`vellum_card::Filter::Chosen(ChosenKind::CardName)`]), as Surgical
        /// Extraction's "cards with the same name as that card", or asks whether an object is one
        /// the resolution names ([`vellum_card::Filter::OneOf`]) or defending player's, so the
        /// interpreter reads those parts of a filter.
        SameName = 80,
        /// A card sets the name of a permanent ([`vellum_card::Modification::SetName`]), so reading
        /// a permanent's name looks for such an ability ([`crate::State::name_set`]).
        SetsNames = 157,
        /// A card replaces only the first coin flips of each turn, so the Trackers store counts
        /// each player's for the turn ([`crate::trackers::Count::CoinsFlipped`]).
        FirstFlipsEachTurn = 171,
        /// A card asks whether a player has cast a spell this game, as Once Upon a Time's "If this
        /// spell is the first spell you've cast this game", so the Trackers store keeps a flag of
        /// each player's that the turn does not clear ([`crate::trackers::GameFlag`]).
        SpellsCastThisGame = 81,
        /// A card reads whether a player cast a noncreature spell this turn, as Deafening
        /// Silence's "Each player can't cast more than one noncreature spell each turn", so the
        /// Trackers store keeps a flag of each player's for the turn
        /// ([`crate::trackers::TurnFlag::NoncreatureSpellCast`]).
        NoncreatureSpellsCast = 82,
        /// A card asks whether a permanent a player controlled left the battlefield this turn, as
        /// revolt and Fatal Push do, so the Trackers store keeps a flag of each player's for the
        /// turn ([`crate::trackers::TurnFlag::LeftBattlefield`]).
        LeftBattlefield = 83,
        /// An activated ability can be activated only once each turn, or an effect lends abilities
        /// so ([`vellum_card::Lends::ActivatedOnceEachTurn`]), so a permanent remembers
        /// which of its abilities were activated this turn.
        AbilityUsedThisTurn = 84,
        /// A mana ability's cost may take cards its controller chooses in their graveyard or hand,
        /// as "{T}, Forage" and "Discard a card: Add {B}." do, so a cost that takes cards from
        /// there too is checked together with its mana.
        CardOutlet = 180,
        /// A trigger fires once for a batch of cards put into a zone at the same time, as "Whenever
        /// one or more cards are put into exile from your library", so zone moves are gathered
        /// into batches before triggers are matched.
        BatchedZoneTriggers = 85,
        /// A trigger fires once for all the permanents that enter together, as "whenever one or
        /// more creatures you control enter" does, so each event that put any onto the
        /// battlefield is matched again once all of them are there.
        BatchedEntries = 181,
        /// A target's filter compares a characteristic with an amount
        /// ([`vellum_card::StatValue::Amount`]), as Clement, the Worrywort's "with lesser mana
        /// value" does, so choosing targets reads the amount.
        BoundsTargets = 183,
        /// A card reads how much mana was spent to cast its spell, so a spell remembers the amount.
        ManaSpent = 86,
        /// A card reads the mana spent on any spell, not only its own, as a trigger on "a spell
        /// cast with mana spent from" a source, so each cast records what paid for it.
        ManaSpentOnAnySpell = 87,
        /// A spell has replicate (see CR 702.56a), so casting asks how many times its replicate
        /// cost is paid, and a cast trigger copies the spell that many times.
        Replicate = 88,
        /// An activated ability costs less to activate by an amount the game reads, or a static
        /// ability makes other sources' activated abilities cost less, so paying an ability's cost
        /// reads that reduction.
        AbilityCostReduction = 89,
        /// A spell forbids spending mana to cast it, so its total cost must be payable
        /// without mana from the caster's pool or sources.
        CantSpendMana = 90,
        /// A face, token or ability can give a creature shadow (see CR 702.28b), so blocking
        /// reads it.
        Shadow = 91,
        /// A card reads the colors of the spells a player cast this turn, as Veil of Summer's "if
        /// an opponent cast a blue or black spell this turn", so the Trackers store keeps the
        /// colors cast by each player for the turn.
        SpellColorsCast = 92,
        /// A card has a static ability that works only while the card is in a zone other than the
        /// battlefield, so the zones off the battlefield are read for such abilities.
        OffBattlefieldSelfStatic = 93,
        /// A spell's modes each have a cost of their own to choose, so casting adds the costs of
        /// the chosen modes to the total cost.
        CostedModes = 94,
        /// A cast restriction compares the spell's mana value with a limit, so the casting
        /// options check that limit for each proposed X.
        DynamicCastLimit = 95,
        /// A card has ascend (see CR 702.131a), so a player who controls ten or more permanents
        /// gets the city's blessing.
        Ascend = 96,
        /// A card reads whether a player gained life this turn, so the Trackers store keeps a flag
        /// of each player's for the turn ([`crate::trackers::TurnFlag::LifeGained`]).
        LifeGained = 97,
        /// A card stops the mana abilities of the permanents a filter accepts, as "Activated
        /// abilities of artifacts can't be activated." does
        /// ([`crate::rule_changes::RuleKind::CantActivateMana`]), so each search for mana sources
        /// asks which permanents it stops. Its test is folded into the one a search makes already,
        /// so a game without such a card asks nothing more.
        ManaLocks = 98,
        /// An ability changes or reads a permanent's Class level or solved designation.
        DesignatedAbilities = 99,
        /// Any card reads how many spells were cast this turn or whether a spell was cast.
        TracksSpellCasts = 100,
        /// A mana production event may need its controller to choose a replacement effect.
        ManaReplacementOrder = 101,
        /// A mana change can affect a tap whose original product is one mana.
        ManaChangesOne = 102,
        /// An activated ability can require sacrificing or returning a chosen permanent after mana
        /// payment.
        ActivationSacrifice = 103,
        /// State triggers, Ascend, static control changes, completed dungeons, effects that end
        /// on a change of control, day and night, or a player's first speed must be checked before
        /// the usual state-based actions.
        BeforeStateActions = 104,
        /// Gaining life may be prevented by a player rule or tracked for a condition.
        LifeGainRules = 105,
        /// An effect or ability can stop a permanent from untapping in its controller's next
        /// untap step (`vellum_card`'s `Effect::SkipNextUntap`), so the untap step reads the
        /// permanents' marks ([`crate::memos::ObjectMarks::SKIPS_NEXT_UNTAP`]).
        SkipsUntap = 106,
        /// A card can put a shield or finality counter on a permanent, so damage to and
        /// destruction of a permanent read its shield counters, and a permanent going to a
        /// graveyard from the battlefield reads its finality counters.
        CounterReplacements = 107,
        /// A face has or grants infect, wither or toxic, so dealing damage reads those of its
        /// source: damage from a source with infect or wither puts -1/-1 counters on a creature,
        /// damage from one with infect gives a player poison counters, and combat damage from one
        /// with toxic gives poison counters too. A face with infect or wither also sets
        /// [`Capability::CounterAnnihilation`], whose state-based action removes the -1/-1 counters
        /// such damage puts on a creature in pairs with its +1/+1 counters (see CR 704.5q).
        DamageKeywords = 108,
        /// A face has split second, a static ability that works while its spell is on the stack,
        /// so priority and activation read the spells on the stack for it.
        StackStatics = 109,
        /// A face has splice, so casting an Arcane spell looks in its caster's hand for cards
        /// with splice.
        Splice = 110,
        /// A face has echo, so a permanent with echo that enters the battlefield or changes control
        /// is marked as owing its echo cost ([`crate::memos::ObjectMarks::ECHO_DUE`]).
        Echo = 111,
        /// A card asks whether a player was dealt damage this turn, as bloodthirst does, so damage
        /// to a player sets a flag of theirs for the turn
        /// ([`crate::trackers::TurnFlag::DealtDamage`]).
        DealtDamageThisTurn = 112,
        /// A face has a choice its controller makes as it attacks, as exert does, so declaring
        /// attackers asks it for each attacker with one.
        AttackChoices = 113,
        /// A face has daybound or nightbound, or makes it day or night, so the beginning of each
        /// turn reads and changes day and night, and permanents with daybound or nightbound
        /// transform.
        DayNight = 114,
        /// The game may have a battle, so attack declarations offer battles as what to attack,
        /// damage to a battle removes defense counters, and the battles' state-based actions are
        /// checked.
        Battles = 115,
        /// A face has start your engines, so a player losing life during an opponent's turn can
        /// raise that opponent's speed, which sets a flag of theirs for the turn
        /// ([`crate::trackers::TurnFlag::SpeedIncreased`]).
        Speed = 116,
        /// A face places -1/-1 counters, as persist and wither do, so a permanent may hold both
        /// +1/+1 and -1/-1 counters, and the state-based action that removes them in pairs is
        /// checked (see CR 704.5q).
        CounterAnnihilation = 117,
        /// A face lets a player look at the top card of their library any time, play lands from
        /// it, cast spells from it or plot cards from it, so the engine marks that card known as
        /// decisions are built and the land plays, casts and special actions at priority look at
        /// it.
        LibraryTop = 118,
        /// An effect lasts until its controller loses control of the spell or the permanent it
        /// becomes, as suspend's haste does (`vellum_card`'s `Duration::WhileControlled`), so the
        /// state-based checks end such an effect once its object's controller changes
        /// ([`crate::State::end_lost_control`]). A card that makes the Ring tempt a player sets it
        /// too, for a Ring-bearer stops being one in the same way
        /// ([`crate::State::end_lost_ring_bearers`]). It also gates the durations bound to a
        /// source ("for as long as you control", "for as long as it remains tapped", "for as long
        /// as it remains on the battlefield"), which the state-based checks end
        /// ([`crate::State::end_unbound`]), and effects that last "until end of combat", which end
        /// as the combat phase ends.
        BoundDurations = 119,
        /// A face has soulbond, so creatures can be paired, and the state-based checks end a pair
        /// that is broken ([`crate::State::end_broken_pairs`]).
        Soulbond = 120,
        /// A cost has a choice of costs ([`vellum_card::CostPart::OneOf`]), as "blight 2 or pay
        /// {1}" and forage are, so casting and activating ask which alternative is paid before the
        /// total cost is found.
        CostChoices = 121,
        /// An activated ability's effect reads what its cost took (`vellum_card`'s
        /// `Objects::Paid`), as station's "the tapped creature's power" and "the sacrificed
        /// creature's toughness" do, so a permanent such an ability's stack entry names keeps its
        /// last-known information as it leaves the battlefield. An effect that reads what an
        /// earlier instruction of its own sacrificed (`Objects::Sacrificed`) also sets it, so a
        /// sacrifice keeps the numbers of what it takes.
        ReadsPaid = 122,
        /// An ability asks whether a permanent is saddled (`vellum_card`'s `Filter::Saddled`), as
        /// Caustic Bronco's attack trigger does of itself, so a saddled permanent that an ability
        /// waiting or on the stack has as its source keeps its last-known information as it leaves
        /// the battlefield.
        ReadsSaddled = 123,
        /// A face's filter, modification or mana ability reads a value chosen as the permanent
        /// entered or as the spell resolved as its X (a chosen player, color, card type, basic
        /// land type or name), so the engine computes the chosen value where the face is read. Set
        /// by "the chosen player" ([`vellum_card::Players::Chosen`]) and by a filter of a chosen
        /// value other than a name ([`vellum_card::Filter::Chosen`]).
        ReadsChosen = 124,
        /// A face says "Cast this spell only …" or is a legendary spell's (see CR 205.4e), so the
        /// priority decision reads the face's cast condition before it offers the cast.
        CastConditions = 125,
        /// A face has sneak, so the declare-blockers step offers the casting options that return
        /// an unblocked attacker to its owner's hand, and the spell remembers what that creature
        /// was attacking.
        SneakWindow = 126,
        /// A card reads devotion, so the session checks which permanents show a devotion count.
        Devotion = 127,
        /// A spell requires a target whose mana value, power or toughness is compared with X.
        XTargets = 128,
        /// A face can forbid a keyword, so a resolving grant checks which abilities each
        /// permanent can gain (see CR 113.11).
        ForbidKeywords = 129,
        /// A card asks which zone a permanent's spell was cast from ([`Condition::CastFrom`]), so
        /// every spell remembers it, and so does the permanent it becomes
        /// ([`crate::Memo::CastFrom`]). Every spell does because a permanent may enter as a copy of
        /// the card that asks.
        RemembersCastZone = 130,
        /// A card asks which zone a permanent entered from
        /// ([`Condition::EnteredOrCastFromYour`]), so each permanent that did not enter from the
        /// stack remembers it ([`crate::Memo::EnteredFrom`]).
        RemembersEntryZone = 194,
        /// A face has or grants lifelink, so a departing damage source can still give its
        /// last controller life (see CR 702.15c).
        Lifelink = 131,
        /// An effect asks whether a permanent was dealt damage this turn.
        PermanentDamaged = 132,
        /// An ability counts its own resolutions this turn.
        CountsResolutions = 133,
        /// A rule change keeps or replaces mana a player would lose as a step or phase ends
        /// ([`vellum_card::PlayerRules::unspent_mana`]), so emptying the mana pools reads the
        /// rules in force (see CR 500.5).
        KeepsUnspentMana = 134,
        /// A card reads the excess damage an instruction dealt ([`Amount::ExcessDamage`]), so an
        /// instruction that deals damage to permanents finds what was lethal to each (see CR
        /// 120.10).
        ExcessDamage = 135,
        /// A card reads how much unspent mana a player has ([`Amount::UnspentMana`]), so a payment
        /// brings the layer results up to date after each change to the pool.
        ReadsUnspentMana = 136,
        /// A card asks whether a player discarded it this turn ([`Condition::YouDiscarded`]), as
        /// mayhem does, so each discarded card remembers its discarder
        /// ([`crate::Memo::DiscardedOn`]).
        Mayhem = 137,
        /// A card asks whether a player played a land or cast a spell from anywhere other than
        /// their hand this turn, so the Trackers store keeps a flag of each player's for the turn
        /// ([`crate::trackers::TurnFlag::PlayedFromElsewhere`]).
        PlayedFromElsewhere = 138,
        /// A card asks how many turns of the game a player has begun, so each turn that is not the
        /// one the turn order alone would give is noted ([`crate::turn::begun`]).
        TurnsBegun = 139,
        /// A filter compares with its source's power ([`vellum_card::StatValue::SourcePower`]), so
        /// choosing a target looks for that comparison in the target's filter. Many more games
        /// have [`Capability::ReadsSourceStats`], which an amount of the source's own sets too.
        ComparesSourcePower = 140,
        /// A rule changes what a spell costs by what it targets ([`vellum_card::Filter::Targets`]),
        /// as "Spells that target this creature cost {2} more" does, or a spell's own cost asks for
        /// evidence of what it targets ([`vellum_card::Measure::TargetsManaValue`]), so a target
        /// choice is checked against what the caster can pay.
        PricesByTargets = 141,
        /// A trigger listens for another ability triggering (see CR 603.3b).
        AbilityTriggers = 142,
        /// A granted ability names the permanent that granted it (`vellum_card`'s
        /// `Objects::Granter`), as Trusty Boomerang's does, so activating one keeps that permanent
        /// and two grants of it are two candidates.
        ReadsGranter = 143,
        /// A target spec compares its targets' creature types ([`vellum_card::TargetSpec::sharing`])
        /// or controllers ([`vellum_card::TargetSpec::different`]) with each other, so a target of
        /// one that leaves the battlefield keeps its last-known information.
        SharingTargets = 144,
        /// A card has a static ability that gives some spells a keyword cost, such as web-slinging,
        /// or a cost of mana to pay rather than their mana cost, so casting offers that way.
        KeyedCostRule = 145,
        /// An instruction reads which cards each player revealed earlier in the same resolution
        /// ([`vellum_card::Objects::RevealedBy`]), so an instruction that reveals cards notes who
        /// revealed each.
        ReadsRevealed = 146,
        /// A face says "If ..., you may cast this spell as though it had flash", so the priority
        /// decision reads the face's condition before it holds the spell to sorcery timing.
        FlashConditions = 147,
        /// A permanent lets its controller cast the cards it exiled
        /// ([`vellum_card::Governed::CastExiledWithThis`]) or play some exiled cards
        /// ([`vellum_card::Governed::PlayFromExile`]), so the priority decision looks for
        /// those cards, and a cast from exile reads the permission's terms.
        CastsExiled = 148,
        /// A permission lets mana of any type be spent to cast a card, or a rule change does for
        /// some spells, so the cost of a cast is checked for it.
        AnyTypeMana = 149,
        /// A permission lasts until its source exiles another card
        /// ([`crate::state::Duration::UntilAnotherExiled`]), so a card's exile ends it.
        UntilAnotherExiled = 150,
        /// A card grants an ability that asks its permanent's controller as the permanent enters,
        /// as "Other Spiders you control have riot." does. Any resolution may then put a
        /// permanent that asks onto the battlefield, and the grants an entering permanent would
        /// have are read for the choices they give it.
        GrantsEntryChoice = 151,
        /// A card grants an ability that makes a rule change, as "It gains 'This creature attacks
        /// each combat if able.'" does, so the abilities granted to a permanent are read for the
        /// rules in force.
        GrantsRule = 152,
        /// A card grants "You may look at the top card of your library any time."
        /// ([`crate::listener::is_look_at_top`]), so what each permanent is granted is read for it.
        GrantsLibraryLook = 200,
        /// A card asks whether a nonland permanent left the battlefield this turn, as void does
        /// ([`vellum_card::Condition::VOID`]), so the Trackers store keeps a flag of each player's
        /// for the turn ([`crate::trackers::TurnFlag::NonlandLeft`]).
        NonlandLeft = 153,
        /// A card asks whether a spell was cast for its warp cost this turn, as void does, so
        /// the Trackers store keeps a flag of each player's for the turn
        /// ([`crate::trackers::TurnFlag::SpellWarped`]).
        SpellsWarped = 154,
        /// A card replaces only the first token creation of each turn, so the Trackers store keeps
        /// a flag of each player's for the turn ([`crate::trackers::Count::TokensCreated`]).
        FirstTokensEachTurn = 155,
        /// An effect names the cards its destroying put into a graveyard after other
        /// instructions (`vellum_card`'s `Objects::DestroyedBySpell`), so a resolution keeps
        /// them.
        ReadsDestroyed = 156,
        /// An effect names what it tapped or milled after other instructions (`vellum_card`'s
        /// `Objects::Tapped`, `Objects::Milled` and `Objects::ExiledThisWay`), so a resolution keeps them.
        ReadsKeptObjects = 204,
        /// A card has a mana ability that takes life ([`crate::table::mana_life`]) or energy
        /// ([`crate::table::mana_energy`]), or that may be activated any number of times
        /// ([`crate::table::is_unlimited`]), so the mana solver counts what its sources take and how often a payment has a use for one.
        LifeOrUnlimitedMana = 159,
        /// A card asks how much combat damage a player was dealt this turn, by what, or with what
        /// a player dealt some, so combat damage is noted as it is dealt (`Count::CombatDamageTaken`,
        /// `Count::CombatDamagerKinds` and `Count::CombatDamageDealtKinds` in [`crate::trackers`]).
        CombatDamageDealt = 160,
        /// A card asks how much noncombat damage a player's sources of a color dealt this turn
        /// (`vellum_card`'s `Tally::NoncombatDamage`), so the Trackers store adds it for each
        /// color of the source as noncombat damage is dealt
        /// ([`crate::trackers::Count::noncombat_damage`]).
        NoncombatDamageByColor = 190,
        /// A card asks whether a permanent has dealt damage
        /// ([`vellum_card::Filter::HasDealtDamage`]), so a permanent's source of damage is marked
        /// ([`crate::memos::ObjectMarks::DEALT_DAMAGE`]).
        DealtDamageMark = 175,
        /// A card asks what dealt damage this turn (`vellum_card`'s `Tally::DamageSources` and
        /// `Filter::DealtDamageAsSourceThisTurn`), so each source of damage is recorded for the
        /// turn ([`crate::State::note_damage_source`]).
        RecordsDamageSources = 196,
        /// A card reads [`vellum_card::Objects::WasAttachedToThis`] or what is attached to the
        /// permanent its ability triggered on ([`vellum_card::Filter::AttachedTo`]), so what is
        /// attached to a permanent is remembered as it leaves the battlefield.
        ReadsFormerAttachments = 161,
        /// A face has more than one restricted mana ability, as Steelswarm Operator does, so a
        /// payment picks the one whose restriction accepts it.
        SeveralRestrictedAbilities = 162,
        /// A permanent reads the mana spent to cast it as it enters: for the counters it enters
        /// with, as Dyadrine, Synthesis Amalgam does, for whether it enters with them, as
        /// Freestrider Commando does, or for a target its enters trigger may
        /// have, as Astelli Reclaimer does. Or an ability reads what was spent on all that
        /// entered together ([`vellum_card::Amount::ManaSpentOnEntrants`]). A spell that enters as a copy of one doesn't read the
        /// amount itself, so in this game every permanent spell carries what was spent on it as
        /// it resolves, and a trigger's targets are compared with the amount.
        EntersReadingManaSpent = 163,
        /// An ability triggers on a Vehicle its source crewed this turn
        /// ([`vellum_card::Filter::CrewedByThisThisTurn`]), or counts the creatures that crewed
        /// its source ([`vellum_card::Amount::CrewersThisTurn`]), so paying a crew cost leaves a memo
        /// on the Vehicle for each creature tapped ([`crate::Memo::CrewedBy`]).
        ReadsCrewedBy = 164,
        /// A card asks whether it is the first time counters were put on a permanent this turn
        /// ([`Condition::FirstCountersThisTurn`]), so each permanent given counters is marked for
        /// the turn ([`crate::memos::ObjectMarks::COUNTERS_PUT`]).
        FirstCounters = 165,
        /// An effect gives an exiled card suspend ([`vellum_card::KeywordEffect::GainSuspend`]).
        GivesSuspend = 166,
        /// An effect protects the next spell a player casts
        /// ([`vellum_card::KeywordEffect::NextSpellCantBeCountered`]).
        ProtectsNextSpell = 167,
        /// An effect gives a card in a graveyard harmonize
        /// ([`vellum_card::GraveyardKeyword::Harmonize`]).
        GivesHarmonize = 170,
        /// A card grants a mana ability whose mana is restricted
        /// ([`crate::table::is_restricted_grant`]), as Mm'menon, the Right Hand does, so a
        /// payment that its restriction accepts looks for one among each permanent's granted
        /// abilities too.
        GrantsRestrictedMana = 172,
        /// A static ability makes some activated abilities, mana abilities among them, cost more
        /// to activate ([`vellum_card::AbilityCost::more`]). A mana ability with no mana in its
        /// cost may then have a price, so no face is a plain source whatever the game does
        /// ([`super::FaceFacts::mana`]), and the mana solver reads each permanent's prices.
        ActivationTax = 173,
        /// An activated or triggered ability names what its source is attached to
        /// ([`vellum_card::Ability::names_attached`]), so that permanent keeps its last-known
        /// information if it leaves while the ability waits ([`crate::State::departed_host`]).
        ReadsDepartedHost = 176,
        /// A card has abilities that a creature dying, or some permanent leaving, caused trigger an
        /// additional time ([`vellum_card::Governed::asks_of_leaving`]), so what each was is kept
        /// while an ability that triggers on its card where it went is matched.
        LeavingCausesAgain = 177,
        /// A card asks who put a lore counter on a Saga this turn
        /// ([`Condition::PutCounterThisTurn`]), so the Saga and the cards exiled with it
        /// remember each such player for the turn ([`crate::Memo::LorePutBy`]).
        LorePutBy = 178,
        /// A card is a Room ([`vellum_card::definition::Shape::Room`]), so a permanent may have
        /// locked doors: an entering one is given its face by the half cast, and a priority
        /// decision looks for a door to unlock.
        Rooms = 179,
        /// A spell's ability asks whether a condition held as the spell was cast
        /// ([`Condition::AsCast`]), so such a spell remembers it as it becomes cast
        /// ([`crate::Memo::HeldAsCast`]).
        HeldAsCast = 182,
        /// A card asks which creatures crewed or saddled its source this turn
        /// ([`vellum_card::Filter::CrewedOrSaddledThisThisTurn`]), so each creature tapped for
        /// such a cost remembers what for ([`crate::Memo::Mounted`]).
        ReadsMountedBy = 184,
        /// An ability triggers as its object becomes a target "for the first time each turn", as
        /// valiant does ([`vellum_card::Ability::first_time_each_turn`]), so each permanent
        /// remembers for the turn the players whose spells and abilities targeted it
        /// ([`crate::Memo::TargetedBy`]).
        TargetedThisTurn = 185,
        /// An effect lasts "until the next end step" ([`vellum_card::Duration::UntilNextEndStep`]),
        /// so the beginning of every end step ends such effects.
        UntilNextEndStep = 186,
        /// A card prints a permission to cast it from a graveyard that holds only under a
        /// condition ([`vellum_card::CastingOption::FromGraveyard`] with `only_if`), so the cards
        /// in a graveyard are asked whether theirs holds.
        ConditionalGraveyardCasts = 187,
        /// The effect of a "one or more permanents enter" ability names those that entered
        /// ([`vellum_card::Ability::names_entrants`]), as Kambal, Profiteering Mayor's does, so the
        /// ability carries them and each keeps its last known information if it leaves before
        /// the ability resolves ([`crate::State::carry_entrants`]).
        CarriesEntrants = 188,
        /// A triggered ability on damage asks what the source of that damage is ("a source you
        /// control", "a creature you control"), so a permanent about to leave keeps its last-known
        /// information for its damage to be matched by ([`crate::State::record_departing_sources`]).
        DamageTriggersReadSource = 174,
        /// A card asks whether a card was put into its graveyard this turn
        /// ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]), so each card put into one
        /// remembers it for the turn ([`crate::Memo::PutIntoGraveyardThisTurn`]).
        ReadsGraveyardArrivals = 189,
        /// An ability triggers on the death of a creature its source dealt damage to this turn
        /// ([`vellum_card::Filter::DealtDamageByThisThisTurn`]), so each permanent dealt damage
        /// remembers what dealt it ([`crate::Memo::DamagedBy`]).
        ReadsDamagedBy = 192,
        /// A card asks which players its source dealt combat damage to this turn
        /// ([`vellum_card::Players::DealtCombatDamageByThisThisTurn`]), so each permanent
        /// remembers them ([`crate::Memo::CombatDamaged`]).
        ReadsDamagedPlayers = 191,
        /// An ability triggers on a player activating any ability
        /// ([`vellum_card::Act::ActivatesAbility`]), so each activation is matched against the
        /// game's act triggers, and not only that of an exhaust ability.
        WatchesActivations = 193,
        /// A cost reveals what its player secretly chose ([`vellum_card::CostAction::RevealChoice`]),
        /// so such an activation is checked against who chose, its resolution reads the value, and
        /// a state dealt for another player draws the choice anew ([`crate::Memo::SecretChoice`]).
        SecretChoices = 197,
        /// A card reads a creature's base power ([`vellum_card::StatValue::BasePower`],
        /// [`vellum_card::Amount::BasePower`]), so each run of the layers keeps the power every
        /// permanent has before counters and other changes apply ([`crate::State::base_power`]).
        ReadsBasePower = 198,
        /// An effect gives a card that is no permanent an activated ability
        /// ([`vellum_card::Effect::GrantCardAbility`],
        /// [`vellum_card::Modification::GrantToCards`]), which priority looks for and which may cost
        /// the card's mana cost ([`vellum_card::CostPart::ItsManaCost`]).
        GivesCardAbilities = 199,
        /// A card asks whether a permanent is or was modified ([`vellum_card::Filter::Modified`]),
        /// so what a cost sacrifices keeps whether it was ([`crate::state::LastKnown::was_modified`]).
        ReadsModified = 201,
        /// A triggered ability says "choose one that hasn't been chosen"
        /// ([`vellum_card::ModeCount::ONE_UNCHOSEN`]), so a permanent that leaves while one of
        /// its own waits keeps the modes chosen for it ([`crate::LastKnown::modes_chosen`]).
        RemembersModes = 202,
        /// A card asks whether a permanent was declared as an attacker in the combat in progress
        /// ([`vellum_card::Filter::AttackedThisCombat`]), so each attacker declared is marked until
        /// the combat phase ends ([`crate::memos::ObjectMarks::ATTACKED_THIS_COMBAT`]).
        AttackedThisCombat = 203,
        /// [`vellum_card::Filter::Suspected`]: a suspected source that leaves is remembered.
        ReadsSuspected = 205,
        /// A cost collects evidence ([`vellum_card::CostPart::evidence`]): views count graveyards.
        CollectsEvidence = 206,
        /// An ability asks whether its own source is tapped, as Rip, Spawn Hunter's does, so a
        /// tapped source of an ability waiting or on the stack keeps its last-known information.
        ReadsTappedSource = 207,
        /// A card acts as it is turned face up ([`vellum_card::Replaced::ThisTurnedFaceUp`]).
        ActsAsTurnedUp = 208,
        /// A card asks what kind of creature crewed its source ([`crate::Memo::CrewedByKinds`]).
        ReadsCrewerKinds = 209,
        /// An ability triggers on a spell damaging its only target ([`crate::Memo::SoleTarget`]).
        ReadsSoleTargets = 210,
        /// A prevention shield asks what a source is ([`crate::State::record_departing_sources`]).
        ShieldsReadSource = 211,
        /// A card grants a replacement of damage ([`crate::listener::replaces_own_damage`]).
        GrantsDamageReplacement = 212,
        /// A card asks how much damage its source was dealt this turn ([`crate::Memo::DamageTaken`]).
        ReadsDamageTaken = 213,
        /// A card has compleated, so a spell has its [`crate::memos::Memo::PhyrexianLife`].
        Compleated = 214,
        /// A card asks what is in a block with a creature, so that is kept as one leaves.
        ReadsBlocks = 215,
        /// An ability has its permanent explore ([`vellum_card::Ability::explores`]).
        ExploresAfterLeaving = 216,
        /// A card asks what kind of source damaged a permanent this turn ([`crate::Memo::Met`]).
        ReadsDamagedByKinds = 217,
        /// An ability notes a creature type for its source ([`crate::State::has_noted_type`]).
        NotesCreatureTypes = 218,
        /// [`vellum_card::Filter::ActivatedThisTurn`]: each permanent activated is marked.
        ReadsActivated = 219,
        /// A face, token or ability can give a Saga read ahead (see CR 702.155a).
        ReadAhead = 220,
        /// [`vellum_card::Lends::ActivatedAnyColor`]: mana of any color pays for lent abilities.
        LentAnyColor = 221,
        /// Damage may leave a planeswalker one counter ([`vellum_card::Rewrite::LeaveOneLoyalty`]).
        LeavesOneLoyalty = 222,
        /// [`Condition::AttackedBattleThisTurn`]: each creature that attacks a battle is marked.
        AttackedBattle = 223,
        /// A card asks about cards played from exile ([`crate::trackers::TurnFlag::PlayedFromExile`]).
        PlayedFromExile = 225,
        /// [`vellum_card::Taken::OneOfEachCastNoncreatureType`]: types cast this turn are kept.
        NoncreatureSpellTypesCast = 224,
        /// A card asks whether a permanent was dealt noncombat damage ([`crate::Memo::NoncombatDamaged`]).
        NoncombatDamaged = 226,
    }
    numbers below Capabilities::BITS;
}
