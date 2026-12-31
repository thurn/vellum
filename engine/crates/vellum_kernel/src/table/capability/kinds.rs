//! The first [`Capability`](super::Capability) variants, which `more_kinds.rs` and `capability.rs` complete.
//!
//! Implements: none. Records which game mechanics the current card pool can use.

/// Declares `Capability` from the variants here and then `$later`, those of `more_kinds.rs` and
/// `capability.rs`.
/// An enum's body cannot be assembled from macro calls, so the whole list is one call of
/// `bit_kinds!`, made from here.
macro_rules! with_opening_capabilities {
    ($($later:tt)*) => {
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
            /// list moves no other. The list is in three files, to keep each within the length limit:
            /// `capability/kinds.rs` starts it, `capability/more_kinds.rs` continues it and
            /// `capability.rs` ends it. A new capability goes in
            /// `capability.rs` and takes the number after the highest one across all three files, or,
            /// once that is not below [`Capabilities::BITS`], the highest number that no variant has.
            /// Never change a variant's number: two variants with one number do not compile, so when
            /// another change has taken yours, choose again by the same rule. A rebase does that by
            /// itself (`tools/src/vellum_tools/capability_merge.py`), so write a new one's number
            /// nowhere else.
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
                /// A card asks what made the mana spent to cast it ([`PaidAmount::ManaSpentFrom`]), or which
                /// spells were cast with the mana it made ([`vellum_card::Rider::WheneverCast`]), or has
                /// an ability with {S} in its cost, so the
                /// mana of such a permanent is marked ([`crate::mana_memory::marks`]). Or an effect has a player
                /// play a card and spend all the mana made for it
                /// ([`vellum_card::CastTerms::mana_only_from_lands`]): not all mana pays for every spell.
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
                /// ([`vellum_card::Face::links_exiled_cost`], [`vellum_card::Face::links_beheld_card`]).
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
                /// A card has an activated ability that works in a graveyard or in exile, gives an emblem
                /// with one, or gives cards one there or in a hand
                /// ([`crate::Capability::GivesCardAbilities`]), so priority decisions also look for those.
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
                /// Control Magic's "You control enchanted creature", or a control-changing effect
                /// whose duration can end in the middle of a turn, so the permanents whose
                /// controller the layers change are found at each state-based action check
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
                /// color ([`vellum_card::Governed::LifeForMana`]) or to pay fewer of them
                /// ([`vellum_card::Governed::LifeForLess`]), so casting asks how much is paid so.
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
                /// top of a library, by a rule or [`vellum_card::Effect::PermitCastFreeFor`], or a limited
                /// number of them for nothing ([`vellum_card::CastTerms::up_to`]), so casting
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
                /// matching a cast, choosing a spell target and pricing a spell pass the source; or a cast
                /// trigger's spell has the name the source chose, as Curse of Silence's does, or shares a
                /// creature type with the source, as Folk Hero's does; or a target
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
                /// A card replaces only the first draw of each turn ([`vellum_card::Draws::FirstEachTurn`]),
                /// or the first that is not the first of a draw step
                /// ([`vellum_card::Draws::FirstExceptDrawStepFirst`]), so the Trackers store counts the
                /// draws each player would have made this turn ([`crate::trackers::Count::WouldDraw`] and
                /// [`crate::trackers::Count::WouldDrawInStep`]).
                FirstDrawsEachTurn = 323,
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
                /// the chosen modes to the total cost. Or each mode beyond the first has an
                /// escalate cost, of mana or of objects.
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
                /// ([`crate::rule_changes::RuleKind::CantActivateMana`]), or of the sources with a
                /// chosen name ([`crate::rule_changes::RuleKind::CantActivateNamedMana`]), so each
                /// search for mana sources asks which it stops. Its test is folded into the one a search makes already,
                /// so a game without such a card asks nothing more.
                ManaLocks = 98,
                /// An ability changes or reads a permanent's Class level or solved designation.
                DesignatedAbilities = 99,
                /// Any card reads how many spells were cast this turn or whether a spell was cast.
                TracksSpellCasts = 100,
                /// A mana production event, or the discard of a card with two madness abilities, may need
                /// a player to choose a replacement effect in the middle of an action, or damage that a
                /// mana ability deals may need them to choose the cards exiled for its prevention,
                /// or whether to prevent it ([`vellum_card::Rewrite::MayPreventCounted`]), or a cost
                /// that mills may meet two replacements whose order matters.
                ManaReplacementOrder = 101,
                /// A mana change can affect a tap whose original product is one mana.
                ManaChangesOne = 102,
                /// An activated ability can require sacrificing or returning a chosen permanent after mana
                /// payment.
                ActivationSacrifice = 103,
                /// State triggers, Ascend, storied, static control changes, completed dungeons, effects that end
                /// on a change of control, day and night, or a player's first speed must be checked before
                /// the usual state-based actions.
                BeforeStateActions = 104,
                /// Gaining life may be prevented by a player rule, tracked for a condition or matched by the
                /// spell that caused it.
                LifeGainRules = 105,
                /// An effect or ability can stop a permanent from untapping in its controller's next
                /// untap step (`vellum_card`'s `Effect::SkipNextUntap`), so the untap step reads the
                /// permanents' marks ([`crate::memos::ObjectMarks::SKIPS_NEXT_UNTAP`]).
                SkipsUntap = 106,
                /// A card can put a shield or finality counter on a permanent, so damage to and
                /// destruction of a permanent read its shield counters, and a permanent going to a
                /// graveyard from the battlefield reads its finality counters.
                CounterReplacements = 107,
                /// A spell's static ability changes what the spells that target it cost
                /// ([`vellum_card::Ability::taxes_spells_that_target_it`]), so finding what a spell
                /// costs reads the spells on the stack too.
                TaxesFromStack = 409,
                $($later)*
            }
            numbers below Capabilities::BITS;
        }
    };
}
