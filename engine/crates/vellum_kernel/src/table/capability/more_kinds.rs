//! The [`Capability`](super::Capability) variants between those of `kinds.rs` and those of
//! `capability.rs`.
//!
//! Implements: none. Records which game mechanics the current card pool can use.

/// Declares `Capability` from the variants of `kinds.rs`, the ones here and then `$later`, those
/// of `capability.rs`.
macro_rules! with_first_capabilities {
    ($($later:tt)*) => {
        with_opening_capabilities! {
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
            /// sacrifice keeps the numbers of what it takes. Scavenge sets it too, since it reads the power
            /// of its own card, which its cost exiled.
            ReadsPaid = 122,
            /// An ability asks whether a permanent is saddled (`vellum_card`'s `Filter::Saddled`), as
            /// Caustic Bronco's attack trigger does of itself, so a saddled permanent that an ability
            /// waiting or on the stack has as its source keeps its last-known information as it leaves
            /// the battlefield.
            ReadsSaddled = 123,
            /// A face's filter, modification or mana ability reads a value chosen as the permanent
            /// entered or as the spell resolved as its X (a chosen player, color, card type, basic
            /// land type or name), so the engine computes the chosen value where the face is read. Set
            /// by "the chosen player" ([`vellum_card::Players::Chosen`]), by "the chosen number"
            /// ([`vellum_card::Amount::ChosenNumber`]) and by a filter of a chosen value
            /// ([`vellum_card::Filter::Chosen`]). Set too by a trigger about an object with the same name
            /// as its source ([`vellum_card::Filter::compares_own_name`]). A permanent that chose a value and that an ability
            /// waiting or on the stack has as its source keeps its last-known information as it leaves
            /// the battlefield.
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
            /// An ability counts its own resolutions or activations this turn.
            CountsResolutions = 133,
            /// A rule change keeps or replaces mana a player would lose as a step or phase ends
            /// ([`vellum_card::PlayerRules::unspent_mana`]), or has the player lose life for it
            /// ([`vellum_card::PlayerRules::UNSPENT_MANA_LOSES_LIFE`]), so emptying the mana pools
            /// reads the rules in force (see CR 500.5).
            KeepsUnspentMana = 134,
            /// A card reads the excess damage an instruction dealt ([`Amount::ExcessDamage`]), so an
            /// instruction that deals damage to permanents finds what was lethal to each (see CR
            /// 120.10).
            ExcessDamage = 135,
            /// A card reads how much unspent mana a player has ([`Amount::UnspentMana`]), or how
            /// much of one color, so a payment
            /// brings the layer results up to date after each change to the pool.
            ReadsUnspentMana = 136,
            /// A card asks whether a player discarded it this turn ([`Condition::YouDiscarded`]), as
            /// mayhem does, or which cards they did ([`vellum_card::Filter::DiscardedByYouThisTurn`]), so each discarded card remembers its discarder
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
            /// A target spec compares its targets' creature types ([`vellum_card::TargetSpec::sharing`]),
            /// card types ([`vellum_card::TargetSpec::sharing_card_type_with`]), mana values
            /// ([`vellum_card::TargetSpec::with_mana_value_at_most_target`])
            /// or controllers ([`vellum_card::TargetSpec::different`]) with each other, so a target of
            /// one that leaves the battlefield keeps its last-known information.
            SharingTargets = 144,
            /// A card has a static ability that gives some spells a keyword cost, such as web-slinging,
            /// or a cost of mana to pay rather than their mana cost, so casting offers that way.
            KeyedCostRule = 145,
            /// An instruction reads which cards each player revealed earlier in the same resolution
            /// ([`vellum_card::Objects::RevealedBy`], [`vellum_card::Objects::RevealedAsNamed`]), so an
            /// instruction that reveals cards notes who revealed each, and one that chooses a card name
            /// notes who chose it.
            ReadsRevealed = 146,
            /// A face says "If ..., you may cast this spell as though it had flash", so the priority
            /// decision reads the face's condition before it holds the spell to sorcery timing.
            FlashConditions = 147,
            /// A permanent lets its controller cast the cards it exiled
            /// ([`vellum_card::Governed::CastExiledWithThis`]) or play some exiled cards
            /// ([`vellum_card::Governed::PlayFromExile`]), or a permission asks for life rather than a
            /// spell's mana cost, so the priority decision looks for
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
            /// A card grants a rule about players, such as "You can't lose the game"
            /// ([`crate::listener::changes_player_rules`]): what permanents are granted is read for it.
            GrantsPlayerRule = 200,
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
            /// instructions (`vellum_card`'s `Objects::DestroyedBySpell`), or counts what they destroyed
            /// (`vellum_card`'s `Amount::DestroyedThisWay`), or reads what the permanents exiled
            /// this way were, so a resolution keeps them.
            ReadsDestroyed = 156,
            /// An effect names what it tapped or milled after other instructions (`vellum_card`'s
            /// `Objects::Tapped`, `Objects::Milled` and `Objects::ExiledThisWay`), so a resolution keeps them.
            ReadsKeptObjects = 204,
            /// A card has a mana ability that takes life ([`crate::table::mana_life`]) or energy
            /// ([`crate::table::mana_energy`]), or that may be activated any number of times
            /// ([`crate::table::is_unlimited`]), or a rule that lets a player pay life for mana, so the mana solver counts what its sources take and how often a payment has a use for one.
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
            /// attached to a permanent is remembered as it leaves the battlefield, by an Aura in
            /// the graveyard too.
            ReadsFormerAttachments = 161,
            /// A face has more than one restricted mana ability, as Steelswarm Operator does, so a
            /// payment picks the one whose restriction accepts it.
            SeveralRestrictedAbilities = 162,
            /// A permanent reads the mana spent to cast it as it enters: for the counters it enters
            /// with, as Dyadrine, Synthesis Amalgam does, for whether it enters with them, as
            /// Freestrider Commando does, or for a target its enters trigger may
            /// have, as Astelli Reclaimer does. Or an ability reads what was spent on all that
            /// entered together ([`vellum_card::PaidAmount::ManaSpentOnEntrants`]). A spell that enters as a copy of one doesn't read the
            /// amount itself, so in this game every permanent spell carries what was spent on it as
            /// it resolves, and a trigger's targets are compared with the amount.
            EntersReadingManaSpent = 163,
            /// An ability triggers on a Vehicle its source crewed this turn
            /// ([`vellum_card::Filter::CrewedByThisThisTurn`]), or counts the creatures that crewed
            /// its source ([`vellum_card::PaidAmount::CrewersThisTurn`]), so paying a crew cost leaves a memo
            /// on the Vehicle for each creature tapped ([`crate::Memo::CrewedBy`]).
            ReadsCrewedBy = 164,
            /// A card asks whether it is the first time counters were put on a permanent this turn
            /// ([`Condition::FirstCountersThisTurn`]) or whether any were, so each permanent given counters is marked for
            /// the turn ([`crate::memos::ObjectMarks::COUNTERS_PUT`]).
            FirstCounters = 165,
            /// An effect gives an exiled card suspend ([`vellum_card::KeywordEffect::GainSuspend`],
            /// [`vellum_card::StackEffect::SuspendAsResolves`]).
            GivesSuspend = 166,
            /// An effect is about the next spell a player casts, which ends it: it can't be countered, has
            /// a keyword or storm, costs less or nothing, may be cast as though it had flash or goes to a hand as it resolves
            /// ([`vellum_card::NextSpellEffect::NextSpellCantBeCountered`],
            /// [`vellum_card::NextSpellEffect::NextSpellMayFlash`], [`vellum_card::NextSpellEffect::NextSpellFree`],
            /// [`vellum_card::KeywordEffect::NextResolveToHand`],
            /// [`vellum_card::NextSpellEffect::NextSpellHas`], [`vellum_card::NextSpellEffect::NextSpellHasStorm`],
            /// [`vellum_card::NextSpellEffect::NextSpellCostsLess`], [`vellum_card::SpellCost::NextLessBy`],
            /// [`vellum_card::SpellCost::NextUndaunted`], [`vellum_card::SpellCost::NextAffinity`]).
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
            /// to activate ([`vellum_card::AbilityCost::more`]), or makes some mana abilities take more life
            /// ([`vellum_card::Governed::ManaAbilitiesCostLife`]). A mana ability with no mana in its
            /// cost may then have a price, so no face is a plain source whatever the game does
            /// ([`super::FaceFacts::mana`]), and the mana solver reads each permanent's prices.
            ActivationTax = 173,
            /// An activated or triggered ability names what its source is attached to
            /// ([`vellum_card::Ability::names_attached`]), so that permanent keeps its last-known
            /// information if it leaves while the ability waits ([`crate::State::departed_host`]).
            ReadsDepartedHost = 176,
            /// A card changes how often abilities trigger when a permanent leaves, including suppressing
            /// them ([`vellum_card::Governed::asks_of_leaving`]), so what each was is kept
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
            /// A spell's ability asks what was so "as you cast this spell" ([`Condition::AsCast`],
            /// [`vellum_card::Amount::AsCast`]), so such a spell remembers it as it becomes cast
            /// ([`crate::Memo::HeldAsCast`], [`crate::Memo::AmountAsCast`]).
            HeldAsCast = 182,
            /// A card asks how much damage it dealt a player this turn, or which permanents dealt a
            /// player damage ([`vellum_card::Filter::DealtDamageToYouThisTurn`]), so damage dealt to a
            /// player is added up for its source ([`crate::State::note_damage_to_player`]).
            DamageToPlayersBySource = 227,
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
            /// condition ([`vellum_card::CastingOption::FromGraveyard`] with `only_if`,
            /// [`vellum_card::CastingOption::FromGraveyardAltExiled`] or
            /// [`vellum_card::CastingOption::FromGraveyardExiled`]), so the cards
            /// in a graveyard are asked whether theirs holds.
            ConditionalGraveyardCasts = 187,
            /// The effect of a "one or more permanents enter" ability names those that entered
            /// ([`vellum_card::Ability::names_entrants`]), as Kambal, Profiteering Mayor's does, so the
            /// ability carries them and each keeps its last known information if it leaves before
            /// the ability resolves ([`crate::State::carry_entrants`]). Or a damage trigger's effect names
            /// the source of the damage ([`crate::State::carry_dealer`]), or an attack trigger asks what its
            /// attackers are ([`crate::last_known::asks_of_attackers`]), or an activated ability's effect
            /// reads each permanent its cost tapped ([`crate::State::record_paid_group`]), kept the same way.
            CarriesEntrants = 188,
            /// A triggered ability on damage asks what the source of that damage is ("a source you
            /// control", "a creature you control"), so a permanent about to leave keeps its last-known
            /// information for its damage to be matched by ([`crate::State::record_departing_sources`]).
            DamageTriggersReadSource = 174,
            /// A card asks whether a card was put into its graveyard this turn
            /// ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]), so each card put into one
            /// remembers it for the turn ([`crate::Memo::PutIntoGraveyardThisTurn`]).
            ReadsGraveyardArrivals = 189,
            /// An ability triggers on or replaces the death of a creature its source dealt damage to this turn
            /// ([`vellum_card::Filter::DealtDamageByThisThisTurn`]), so each permanent dealt damage
            /// remembers what dealt it ([`crate::Memo::DamagedBy`]).
            ReadsDamagedBy = 192,
            /// A card asks which players its source dealt combat damage to this turn
            /// ([`vellum_card::Players::DealtCombatDamageByThisThisTurn`]), so each permanent
            /// remembers them ([`crate::Memo::CombatDamaged`]).
            ReadsDamagedPlayers = 191,
            /// An ability triggers on a player activating any ability
            /// ([`vellum_card::Act::ActivatesAbility`]) or a loyalty ability
            /// ([`vellum_card::Act::ActivatesLoyalty`]), so each activation is matched against the
            /// game's act triggers, and not only that of an exhaust ability.
            WatchesActivations = 193,
            /// A cost reveals what its player secretly chose ([`vellum_card::Cost::reveals_secret`]),
            /// so such an activation is checked against who chose, its resolution reads the value, and
            /// a state dealt for another player draws the choice anew ([`crate::Memo::SecretChoice`],
            /// [`crate::Memo::SecretOpponent`]).
            SecretChoices = 197,
            /// A card reads a creature's base power ([`vellum_card::StatValue::BasePower`],
            /// [`vellum_card::Amount::BasePower`]), so each run of the layers keeps the power every
            /// permanent has before counters and other changes apply ([`crate::State::base_power`]).
            ReadsBasePower = 198,
            /// An effect gives a card in a graveyard, a hand or exile an activated ability
            /// ([`vellum_card::Effect::GrantCardAbility`], [`vellum_card::KeywordEffect::GainInExile`],
            /// [`vellum_card::Modification::GrantToCards`]), which priority looks for and which may cost
            /// the card's mana cost ([`vellum_card::CostPart::ItsManaCost`]). Or an ability costs mana for
            /// an amount ([`vellum_card::CostPart::GenericMana`]) or the mana cost of a card it exiles
            /// ([`vellum_card::CostPart::PaidCardManaCost`]), which the same reader works out.
            GivesCardAbilities = 199,
            /// A card asks whether a permanent is or was modified ([`vellum_card::Filter::Modified`]),
            /// so a permanent that leaves keeps whether it was ([`crate::state::LastKnown::was_modified`]).
            ReadsModified = 201,
            /// An ability chooses a mode or a card name "that hasn't been chosen"
            /// ([`vellum_card::ModeCount::ONE_UNCHOSEN`]), so a permanent that leaves while one of
            /// its own waits keeps the modes chosen for it ([`crate::LastKnown::modes_chosen`]).
            RemembersModes = 202,
            /// A card asks whether a permanent was declared as an attacker in the combat in progress
            /// ([`vellum_card::Filter::AttackedThisCombat`],
            /// [`vellum_card::Condition::AttackedAlongside`]), so each attacker declared is marked until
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
            /// A replacement of damage asks what the spell that deals it targets
            /// ([`crate::Memo::ResolvingTarget`]).
            ReadsResolvingTargets = 407,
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
            /// An ability has its permanent explore or connive
            /// ([`vellum_card::Ability::explores_or_connives`]).
            ExploresAfterLeaving = 216,
            /// A card asks what kind of source damaged a permanent this turn ([`crate::Memo::Met`]).
            ReadsDamagedByKinds = 217,
            /// An ability notes life or a creature type for its source ([`crate::State::has_noted_type`]).
            NotesForSource = 218,
            /// [`vellum_card::Filter::ActivatedThisTurn`]: each permanent activated is marked.
            ReadsActivated = 219,
            /// A face, token or ability can give a Saga read ahead (see CR 702.155a).
            ReadAhead = 220,
            /// [`vellum_card::Lends::spending`]: mana of another color pays for lent abilities.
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
            /// An effect may last until its card is cast from exile ([`crate::State::end_until_cast`]).
            UntilCastFromExile = 228,
            /// A card asks whose ability exiled a card ([`crate::Memo::ExiledBy`]).
            ReadsExilers = 229,
            /// A permanent may replace the destruction of its host or of others: umbra armor,
            /// [`vellum_card::Replaced::Destroyed`] or [`vellum_card::Replaced::DestroyedMatching`].
            ReplacesDestruction = 230,
            /// A spell can't target some permanents as it is cast
            /// ([`vellum_card::Governed::CantTargetWhenCasting`]), or can only be cast now for the target it
            /// has ([`vellum_card::Face::flash_if_targeting`]). Or some permanents can't be enchanted, so
            /// no Aura spell can target them ([`vellum_card::Governed::BecomeEnchanted`]).
            LimitsCastTargets = 231,
            /// Damage from all sources must be gathered before its results are applied.
            GatherDamage = 232,
            /// A static ability finds permanents with a keyword or toxic in layer 6, or applies as long as
            /// one has it, where others may give or take it ([`vellum_card::Filter::Keywords`], [`vellum_card::Filter::WithToxic`]).
            ReadsKeywordsInLayer6 = 233,
            /// A static ability's "as long as" compares the counters a player has, or its amount counts them
            /// ([`crate::static_ability::Inputs::PLAYER_COUNTERS`]), so the poison counters of combat
            /// damage are given once all of it is dealt.
            LayersReadPlayerCounters = 234,
            /// A trigger counts what was attached to a permanent that died
            /// ([`vellum_card::Amount::WereAttached`]), so it keeps that number as it triggers.
            CountsFormerAttachments = 235,
            /// An ability asks whether its source exploited the creature that died
            /// ([`Condition::ExploitedByThis`]), so exploit notes it ([`crate::State::note_exploited`]).
            AsksExploited = 236,
            /// An effect gives cards in exile a triggered ability
            /// ([`vellum_card::KeywordEffect::GainInExile`]), which trigger matching finds there.
            GivesExiledTriggers = 239,
            /// An activated ability says that only its controller's opponents may activate it
            /// ([`vellum_card::Ability::opponents_only`]) or that any player may
            /// ([`vellum_card::Ability::any_player`]), so activation looks at their permanents.
            OpponentsActivate = 237,
            /// An effect links the cards it exiled to the tokens it created for them
            /// ([`vellum_card::KeywordEffect::LinkExiled`]).
            LinksTokens = 238,
            /// An effect lets a player play a card they own from outside the game
            /// ([`vellum_card::Bring::PlayFromOutsideThisTurn`]), or a permanent does on each of their turns
            /// ([`Capability::OffersEachTurn`]), and the card then has an object
            /// ([`crate::State::offer_sideboard`]).
            OffersSideboard = 240,
            /// A permanent lets its controller play a card they own from outside the game on each of their
            /// turns ([`vellum_card::Ability::play_from_graveyard_or_outside_each_turn`]), so those cards get
            /// objects before the player decides at priority, and lose them once the permission is used.
            OffersEachTurn = 330,
            /// A card has a mana ability with a mana price that works from its owner's graveyard
            /// ([`crate::table::is_graveyard_mana`]), so the mana solver looks there for sources.
            GraveyardMana = 241,
            /// A card asks how often a permanent attacked this turn ([`vellum_card::Amount::AttacksThisTurn`])
            /// or whom ([`vellum_card::Players::AttackedByThisTurn`]), kept in [`crate::Memo::Attacks`].
            RemembersAttacks = 242,
            /// A card asks whether a player attacked with it this turn
            /// ([`Condition::AttackedWithThis`]), so the cards exiled with an attacker remember its attacks
            /// as it does ([`crate::State::count_attack_for_exiled`]). Always with
            /// [`Capability::RemembersAttacks`].
            ExiledRemembersAttacks = 336,
            /// An ability triggers at the beginning of a combat its effect added
            /// ([`vellum_card::Trigger::beginning_of_that_combat`]), so the turn asks whether that combat
            /// is still to come.
            WaitsForAddedCombat = 243,
            /// A card has a static ability that works only in a graveyard, as Wonder does
            /// ([`crate::elsewhere::in_graveyard`]), so the layers list those of the cards there, whose
            /// moves mark the layer results stale.
            GraveyardStatics = 244,
            /// A card has or gives trample over planeswalkers, so combat damage assigned to a planeswalker
            /// past its loyalty may go to its controller (see CR 702.19c).
            TrampleOverPlaneswalkers = 245,
            /// A card has a static ability that gives a spell a triggered ability: its own, as "This spell
            /// has cascade as long as ..." does ([`crate::elsewhere::on_the_stack`]), or others, as "Sliver
            /// spells you cast have cascade." does ([`vellum_card::Modification::GrantToCards`]). So an event
            /// is matched against what the spells on the stack give themselves and are given.
            GivesItsSpellTriggers = 246,
            /// Damage may reduce a player's life total only to a number
            /// ([`vellum_card::Rewrite::DamageLifeFloor`]).
            DamageLifeFloor = 247,
            /// An ability deals damage to the player or planeswalker that a creature attacks
            /// ([`vellum_card::Recipients::AttackedBy`]), so a trigger on one creature's attack or block
            /// records which planeswalker it was.
            NamesAttacked = 249,
            /// An ability triggers on a player paying life ([`vellum_card::Act::PaysLife`]), so each
            /// payment of life is matched against the game's act triggers.
            WatchesLifePaid = 248,
            /// A permanent has the abilities of the top card of a library
            /// ([`vellum_card::LentFrom::LibraryTop`]), so a spell cast from there is offered without the
            /// mana those abilities make, and the casting is noted before anything is paid for it.
            LendsLibraryTop = 250,
            /// A card asks whether a player surveilled this turn
            /// ([`crate::trackers::TurnFlag::Surveiled`]).
            Surveiled = 251,
            /// A card asks whether a creature blocked this turn ([`crate::Memo::BlockedThisTurn`]).
            ReadsBlockedThisTurn = 253,
            /// A card asks whether a card was put into a graveyard this combat
            /// ([`crate::Memo::PutIntoGraveyardThisCombat`]).
            ReadsCombatArrivals = 254,
            /// An ability triggers on loyalty counters being removed, which damage does without an event
            /// of its own, so the loyalty of each planeswalker is compared before and after damage.
            WatchesLoyaltyLost = 252,
            /// A card counts how many players have lost the game ([`vellum_card::Amount::PlayersLost`]),
            /// so each loss is recorded in [`crate::trackers::Trackers`].
            PlayersLost = 351,
            /// A commander is the color its owner chooses before the game begins
            /// ([`vellum_card::Ability::choose_commander_color`]), so the game asks for it, and the
            /// colors of a commander read it ([`crate::State::defined_commander_color`]).
            ChoosesCommanderColor = 362,
            /// A card adds the names of all cards of a kind to those of a permanent
            /// ([`vellum_card::Modification::AllNames`]), so comparing a permanent's name looks for
            /// such an ability ([`crate::State::names_of`]).
            AddsAllNames = 368,
            /// An effect lets a player be dealt the damage that creatures would be dealt
            /// ([`vellum_card::Rewrite::MayBeDealtToYou`]), so damage and mana payments ask whether one
            /// is in force.
            MayTakeDamage = 383,
            /// A static ability asks who the monarch is ([`vellum_card::Condition::Holds`]), so a new
            /// monarch marks the layer results stale ([`crate::State::crown_moved`]).
            LayersReadMonarch = 369,
            /// A card reads the life paid to activate an ability
            /// ([`vellum_card::PaidAmount::LifePaidToActivate`]), so an activation that took another
            /// amount than its cost's own parts say records it ([`crate::State::record_life_paid`]).
            ReadsActivationLife = 430,
            /// A card asks whether a creature that died was blocking
            /// ([`vellum_card::Condition::WasBlockingAtDeath`]), so its last-known information
            /// says so.
            ReadsBlockingAtDeath = 402,
            /// An ability triggers on another activated by spending some amount of mana
            /// ([`vellum_card::ManaEvent::ActivatesSpending`]), so each payment for an activated
            /// ability is counted ([`crate::State::note_activation_mana`]).
            CountsActivationMana = 440,
            /// A static ability affects the permanents with a mana ability
            /// ([`vellum_card::Filter::HasManaAbility`]), so the layers make every ability readable
            /// before layer 7 ([`crate::derive::Rederive::settle_abilities`]).
            LayersReadManaAbilities = 441,
            /// A static ability changes the toughness of each permanent it affects by an amount that
            /// reads that toughness ([`crate::static_ability::reads_own_toughness`]), so layer 7c
            /// applies it after everything else there.
            LayersReadToughness = 405,
            /// A card is exiled as it would enter unless mana was spent to cast it
            /// ([`vellum_card::Replaced::ThisEntersUnpaid`]), so each entry asks what it, or what
            /// it copies, was paid with.
            EntersUnlessPaid = 417,
            /// A card counts a party ([`vellum_card::Amount::Party`]), so views look for the
            /// cards that show one.
            CountsParty = 412,
            $($later)*
        }
    };
}
