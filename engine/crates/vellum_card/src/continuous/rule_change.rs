//! Changes to the rules of the game rather than to objects' characteristics ([`RuleChange`]).

use super::PlayerRules;
use crate::characteristics::Keywords;
use crate::cost::{CostKeyword, CostPart};
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::mana::{ManaColor, ManaCost};
use crate::{CounterKind, GrantIx, Zone, ZoneSet};

pub mod ability_docs;
mod ability_sources;
mod about;
mod another_cost;
mod assigns;
mod blocked_by;
pub mod cap_docs;
mod cause;
pub mod combat_docs;
pub mod cost_docs;
mod crew_power;
pub mod crewing_docs;
mod damaged_by_target;
mod equip;
pub mod exile_docs;
mod exiled;
mod first_spell;
pub mod graveyard_docs;
mod hand_size;
pub mod keyword_docs;
pub mod land_docs;
pub mod library_docs;
pub mod life_docs;
mod linked_cast;
pub mod loyalty_docs;
pub mod mana_docs;
mod named;
mod of_permanents;
pub mod opponent_docs;
pub mod permission_docs;
mod player_words;
mod record;
pub mod removal_docs;
mod seat_direction;
mod shared;
mod spell_cost;
mod spell_words;
pub mod step_docs;
pub mod trigger_docs;
pub mod turning_docs;
mod when;
mod words;
pub use ability_sources::AbilitySources;
pub use about::Group;
pub use another_cost::GraveyardCasts;
pub use assigns::Assigns;
pub use blocked_by::BlockedBy;
pub use cause::{TriggerCause, TriggerSources};
pub use crew_power::CrewPower;
pub use equip::EquipRule;
pub use exiled::ExiledCasts;
pub use first_spell::FirstKeyword;
pub use hand_size::HandSize;
pub use linked_cast::LinkedCast;
pub use named::Named;
pub use of_permanents::PermanentRule;
pub use record::RuleChange;
pub use seat_direction::SeatDirection;
pub use shared::{
    CANT_BE_COUNTERED, DETAINED, GOADED, IGNORED, MANA_ONLY_FROM_LANDS, NEXT_SPELL_COSTS_LESS,
    NEXT_SPELL_HAS, NEXT_SPELL_LIFE_COST, NEXT_SPELL_OF_TYPE_FREE, NEXT_SPELL_REDUCTION,
    ONLY_CHOSEN_ATTACK, next_spell_of_type_free_rule, payment_keyword,
};
pub(crate) use shared::{next_spell_costs_less_rule, next_spell_has_rule};
pub use spell_cost::{AFFINITY_FOR_ARTIFACTS, SpellCost, UNDAUNTED};
pub use when::When;

/// What a [`RuleChange`] governs the timing of.
#[derive(Clone, Copy, Debug)]
pub enum Governed {
    /// Casting the spells a filter accepts, read of each spell's own characteristics.
    CastSpells(Filter),
    /// Each affected player may cast at most `limit` matching spells per turn.
    SpellCap { spells: Filter, limit: u8 },
    /// "You can cast only one more spell this turn." [Rules](cap_docs#morespellsthisturn).
    MoreSpellsThisTurn(u8),
    /// "Can't venture into the dungeon more than once each turn." [Rules](cap_docs#venturecap).
    VentureCap(u8),
    /// "Spells with the chosen name can't be cast." [Rules](cap_docs#castnamed).
    CastNamed(Named),
    /// Taking a named step. With [`When::Never`], each affected player skips that step.
    TakeStep(crate::TurnStep),
    /// Taking any phase of this kind: with [`When::Never`], each affected player skips them all.
    TakePhase(crate::TurnPhase),
    /// Activating the loyalty abilities of these permanents, or of a [`Group`].
    ActivateLoyaltyAbilities(Objects),
    /// "This creature can't block." [Rules](combat_docs#block).
    Block(Objects),
    /// Untapping these permanents, or a [`Group`], during their controller's untap step.
    UntapInUntapStep(Objects),
    /// Untapping in other players' untap steps. [Rules](step_docs#untapduringuntapstepof).
    UntapDuringUntapStepOf { objects: Objects, players: Players },
    /// "You draw a card during each opponent's draw step." [Rules](step_docs#drawduringdrawstepof).
    DrawDuringDrawStepOf(Players),
    /// Choosing a card in a graveyard as a target. [Rules](opponent_docs#targetgraveyardcards).
    TargetGraveyardCards,
    /// "Players and permanents can't be the targets of spells or activated abilities."
    /// [Rules](opponent_docs#targetwithspellsoractivated).
    TargetWithSpellsOrActivated,
    /// The creature may block any number of attackers. [Rules](combat_docs#blockanynumber).
    BlockAnyNumber(Objects),
    /// Each may block this many attackers more. [Rules](combat_docs#blockadditional).
    BlockAdditional(Objects, u8),
    /// The same, by an amount read at declaration. [Rules](combat_docs#blockadditionalamount).
    BlockAdditionalAmount(Objects, &'static Amount),
    /// These creatures can block though tapped. [Rules](combat_docs#blockthoughtapped).
    BlockThoughTapped(Objects),
    /// "Pay {X}, the spell's mana value." [Rules](combat_docs#paymanavalueinstead).
    PayManaValueInstead(Filter),
    /// Attacking, as "This creature can't attack." says. [Rules](combat_docs#attack).
    Attack(Objects),
    /// Attacking "you" or your planeswalkers. [Rules](combat_docs#attackyouoryourplaneswalkers).
    AttackYouOrYourPlaneswalkers(Objects),
    /// Attacking "you" or any permanent you control. [Rules](combat_docs#attackyouoryourpermanents).
    AttackYouOrYourPermanents(Objects),
    /// Attacking opponents among these players, or their planeswalkers, with these creatures.
    /// [Rules](combat_docs#attackplayersorplaneswalkers).
    AttackPlayersOrPlaneswalkers(Objects, Players),
    /// Attacking "you" (not your planeswalkers) with these creatures (see CR 508.1c). Of
    /// [`Players::ThatPlayer`] it is what a resolved effect says of "creatures they control".
    AttackYou(Objects),
    /// Attacking their owner with these creatures. [Rules](combat_docs#attackitsowner).
    AttackItsOwner(Objects),
    /// Its owner or their planeswalkers. [Rules](combat_docs#attackitsownerorplaneswalkers).
    AttackItsOwnerOrPlaneswalkers(Objects),
    /// "This creature can't attack a player it has already attacked this turn." [Rules](combat_docs#cannotrepeatdefender).
    CannotRepeatDefender,
    /// "Abilities of artifacts can't be activated." [Rules](ability_docs#activateabilities).
    ActivateAbilities {
        sources: AbilitySources,
        mana_abilities: bool,
    },
    /// "Its activated abilities can't be activated." [Rules](ability_docs#activateabilitiesof).
    ActivateAbilitiesOf(Objects),
    /// Activating other than mana and loyalty.
    /// [Rules](ability_docs#activateabilitiesexceptmanaandloyalty).
    ActivateAbilitiesExceptManaAndLoyalty(AbilitySources),
    /// "Their activated abilities with {T} in their costs can't be activated."
    /// [Rules](ability_docs#activatetapabilities).
    ActivateTapAbilities(AbilitySources),
    /// "That spell can't be countered." [Rules](ability_docs#counter).
    Counter(Objects),
    /// Spells matching `by` can't counter these objects ([rules](opponent_docs#counterby)).
    CounterBy { objects: Objects, by: Filter },
    /// "Spells and abilities can't be countered." [Rules](ability_docs#counterany).
    CounterAny,
    /// "Damage can't be prevented." [Rules](ability_docs#preventdamage).
    PreventDamage { combat_only: bool },
    /// "Damage dealt by [source] can't be prevented." [Rules](ability_docs#preventdamageby).
    PreventDamageBy { combat_only: bool, source: Filter },
    /// "Noncreature spells cost {1} more to cast." [Rules](cost_docs#spellcosts).
    SpellCosts {
        spells: Filter,
        change: SpellCost,
        nth: Option<u8>,
    },
    /// "Enchanted artifact's activated abilities cost {2} less." [Rules](cost_docs#abilitycosts).
    AbilityCosts(super::AbilityCost),
    /// [`Governed::AbilityCosts`] by an amount the game counts. [Rules](cost_docs#abilitycostsby).
    AbilityCostsBy {
        cost: super::AbilityCost,
        less: &'static Amount,
    },
    /// "Activated abilities of these cost this much more to activate: this cost part."
    /// [Rules](cost_docs#abilitycostpart).
    AbilityCostPart {
        cost: super::AbilityCost,
        part: &'static CostPart,
    },
    /// What the players pay to unlock doors, by a fixed change ([`RuleChange::unlock_costs`]).
    UnlockCosts(SpellCost),
    /// "You may pay {0} rather than pay their mana costs." [Rules](cost_docs#alternativecost).
    AlternativeCost {
        spells: Filter,
        from: Option<crate::ids::Zone>,
        cost: Option<ManaCost>,
        parts: &'static [CostPart],
        nth: Option<u8>,
        own_turn: bool,
        once_each_turn: bool,
    },
    /// "Each legendary spell you cast has web-slinging {G}{W}{U}." [Rules](cost_docs#keyedcost).
    KeyedCost {
        spells: Filter,
        keyword: CostKeyword,
        cost: ManaCost,
    },
    /// "Artifact cards in your hand have warp {2}{R}." [Rules](keyword_docs#grantwarp).
    GrantWarp { cards: Filter, cost: ManaCost },
    /// A free cast once each of your turns. [Rules](cost_docs#castfreeonceeachturn).
    CastFreeOnceEachTurn { spells: Filter, from: ZoneSet },
    /// Paying life equal to mana value instead of mana cost once each of your turns.
    /// [Rules](cost_docs#lifeformanavalueonce).
    LifeForManaValueOnce { spells: Filter, from: ZoneSet },
    /// Collect evidence 10 rather than pay. [Rules](cost_docs#collectevidenceinstead).
    CollectEvidenceInstead { spells: Filter, evidence: u8 },
    /// "Spells you cast have delve." [Rules](cost_docs#grantpayment).
    GrantPayment { spells: Filter, keyword: Keywords },
    /// Give matching spells the indexed ability as they are cast.
    GrantCastAbility { spells: Filter, grant: GrantIx },
    /// Give the first matching spell a player casts each turn the indexed ability as it is cast.
    GrantFirstCastAbility { spells: Filter, grant: GrantIx },
    /// "The first historic spell you cast each turn has convoke."
    /// [Rules](keyword_docs#grantfirstcastkeyword).
    GrantFirstCastKeyword {
        spells: Filter,
        keyword: FirstKeyword,
    },
    /// "For each {B} in a cost, you may pay 2 life." [Rules](cost_docs#lifeformana).
    LifeForMana(ManaColor),
    /// "You may pay 1 life. If you do, add {C}." [Rules](life_docs#paylifeformana).
    PayLifeForMana { life: u8, color: ManaColor },
    /// "You may pay 2 life" for a spell that costs {U} less. [Rules](life_docs#lifeforless).
    LifeForLess { spells: Filter, color: ManaColor },
    /// "Players can't pay life to cast spells." [Rules](life_docs#paylifetocastoractivate).
    PayLifeToCastOrActivate,
    /// Life and nonland permanents can't pay costs.
    /// [Rules](life_docs#forbidmanalifeandnonlandsacrifice).
    ForbidManaLifeAndNonlandSacrifice,
    /// Life and creatures can't pay costs. [Rules](life_docs#forbidlifeandcreaturesacrifice).
    ForbidLifeAndCreatureSacrifice,
    /// "This land's mana costs 1 life more." [Rules](cost_docs#manaabilitiescostlife).
    ManaAbilitiesCostLife { of: Objects, life: u8 },
    /// "Each creature spell you cast has emerge." [Rules](keyword_docs#grantemerge).
    GrantEmerge { spells: Filter },
    /// "Each Vampire card you own has madness." [Rules](keyword_docs#grantmadness).
    GrantMadness(Filter),
    /// "Instant and sorcery spells you control have rebound." [Rules](keyword_docs#grantrebound).
    GrantRebound(Filter),
    /// "Instant spells you control have split second." [Rules](keyword_docs#grantsplitsecond).
    GrantSplitSecond(Filter),
    /// "Each red instant spell you cast has conspire." [Rules](keyword_docs#grantconspire).
    GrantConspire(Filter),
    /// "Each noncreature spell you cast from exile has conspire." Grant conspire only when a
    /// matching spell was cast from a listed zone. [Rules](keyword_docs#grantconspirefrom).
    GrantConspireFrom { spells: Filter, from: ZoneSet },
    /// "Each instant spell you cast has casualty 1." [Rules](keyword_docs#grantcasualty).
    GrantCasualty { spells: Filter, minimum: u8 },
    /// "Elemental spells you cast gain evoke {4}." [Rules](keyword_docs#grantevoke).
    GrantEvoke {
        filter: Filter,
        from: Zone,
        cost: ManaCost,
    },
    /// "Creature spells you cast gain offspring {2} as you cast them." Grant a separate optional
    /// offspring cost and its linked enters trigger (CR 702.175a–b).
    GrantOffspring { spells: Filter, cost: ManaCost },
    /// Matching creature spells have blitz for their mana cost.
    /// [Rules](keyword_docs#grantblitzatmanacost).
    GrantBlitzAtManaCost(Filter),
    /// Pay any more mana for that many counters. [Rules](cost_docs#paymoreforcounters).
    PayMoreForCounters {
        spells: Filter,
        counter: CounterKind,
    },
    /// "Each instant and sorcery spell you cast has replicate. The replicate cost is equal to its
    /// mana cost."
    GrantReplicate(Filter),
    /// "Artifact spells you cast have replicate {2}{U}." [Rules](keyword_docs#grantreplicatecost).
    GrantReplicateCost { spells: Filter, cost: ManaCost },
    /// What [`PlayerRules`] names, of the players themselves. [Rules](ability_docs#player).
    Player(PlayerRules),
    /// "Your maximum hand size is reduced by four." [Rules](ability_docs#maximumhandsize).
    MaximumHandSize(HandSize),
    /// "You may spend mana as though it were mana of any color to activate abilities of
    /// [permanents]" ([rules](mana_docs#spendasanycolor)).
    SpendAsAnyColor(Filter),
    /// "You may tap lands you don't control for mana. Spend this mana only to cast spells."
    /// [Rules](mana_docs#tapotherslandsformana).
    TapOthersLandsForMana,
    /// Mana of any type can be spent. [Rules](permission_docs#spendanytypetoactivate).
    SpendAnyTypeToActivate(Objects),
    /// "You may spend blue mana as though it were mana of any color to pay the activation costs of
    /// [objects'] abilities" ([rules](mana_docs#spendcolorasanycolor)).
    SpendColorAsAnyColor(crate::ManaColor, Objects),
    /// When equip abilities can be activated, or what the first one costs ([`EquipRule`]).
    Equip(EquipRule),
    /// "You can spend mana of any type to cast creature spells" ([rules](mana_docs#spendanytypetocast)).
    SpendAnyTypeToCast(Filter),
    /// "For one spell this turn, you may spend mana as though it were mana of any type to pay that
    /// spell's mana cost." [Rules](mana_docs#spendanytypeforonespell).
    SpendAnyTypeForOneSpell,
    /// "You may spend mana as though it were mana of any color to cast Case spells"
    /// ([rules](mana_docs#spendasanycolortocast)).
    SpendAsAnyColorToCast(Filter),
    /// Any mana as any color, for every cost. [Rules](permission_docs#spendasanycolorforanything).
    SpendAsAnyColorForAnything,
    /// "You may spend white mana as though it were mana of any color. You may spend other mana only
    /// as though it were colorless mana." [Rules](permission_docs#spendonlyas).
    SpendOnlyAs { color: crate::ManaColor },
    /// "You may spend white mana as though it were red mana." [Rules](permission_docs#spendcolorascolor).
    SpendColorAsColor {
        from: crate::ManaColor,
        to: crate::ManaColor,
    },
    /// "All creatures able to block [objects] do so." [Rules](combat_docs#mustblock).
    MustBlock(Objects),
    /// "[Objects] must be blocked if able". [Rules](combat_docs#mustbeblocked).
    MustBeBlocked(Objects),
    /// For each attacker, at least one able creature in the named set must block it.
    RequireBlock {
        attackers: Objects,
        blockers: &'static Objects,
    },
    /// "All [blockers] able to block [attackers] do so". [Rules](combat_docs#mustblockby).
    MustBlockBy {
        attackers: Objects,
        blockers: &'static Filter,
    },
    /// These attackers can be blocked only as `by` allows. [Rules](combat_docs#blockedby).
    BlockedBy { attackers: Objects, by: BlockedBy },
    /// These can block only attackers the filter accepts. [Rules](combat_docs#blocksonly).
    BlocksOnly {
        blockers: Objects,
        attackers: &'static Filter,
    },
    /// "[Objects] can block [attackers] as though it had reach". [Rules](combat_docs#reachagainst).
    ReachAgainst(Objects, &'static Filter),
    /// These can block creatures with shadow. [Rules](combat_docs#blocksshadow).
    BlocksShadow(Objects),
    /// "As though [these] had shadow". [Rules](combat_docs#blocksasthoughshadow).
    BlocksAsThoughShadow(Objects),
    /// These can block creatures with landwalk. [Rules](combat_docs#blockdespitelandwalk).
    BlockDespiteLandwalk(Objects),
    /// "Can attack as though it didn't have defender". [Rules](combat_docs#attackdespitedefender).
    AttackDespiteDefender(Objects),
    /// Ignore defender only against those players. [Rules](combat_docs#attackdespitedefenderagainst).
    AttackDespiteDefenderAgainst(Players),
    /// "These creatures can attack [those players and their planeswalkers] as though they had
    /// haste". [Rules](combat_docs#attackasthoughhasty).
    AttackAsThoughHasty {
        creatures: Objects,
        defenders: Option<Players>,
    },
    /// "[Objects] attacks each combat if able". [Rules](combat_docs#mustattack).
    MustAttack(Objects),
    /// "[Objects] blocks this turn if able", whatever it blocks. [Rules](combat_docs#blocksanyifable).
    BlocksAnyIfAble(Objects),
    /// The creature an effect goaded. [Rules](combat_docs#goaded).
    Goaded,
    /// "[Objects] are goaded", for now. [Rules](combat_docs#goadedmatching).
    GoadedMatching(Objects),
    /// "[Creatures] can't attack or block alone": a restriction on each of these creatures
    /// as an attacker if `attack`, and as a blocker if `block`. [Rules](combat_docs#alone).
    Alone {
        attack: bool,
        block: bool,
        creatures: Objects,
    },
    /// "[Creatures] can't attack/block unless a creature with greater power also does" (see CR 508.1c, 509.1b).
    UnlessGreaterPower {
        attack: bool,
        block: bool,
        creatures: Objects,
    },
    /// "[Creatures] can't attack unless at least [others] other creatures attack", and the same of
    /// blocking. [Rules](combat_docs#unlessothers).
    UnlessOthers {
        attack: bool,
        block: bool,
        creatures: Objects,
        others: u8,
    },
    /// "[Creatures] can't attack or block unless a matching creature also does."
    /// [Rules](combat_docs#unlessalso).
    UnlessAlso {
        attack: bool,
        block: bool,
        creatures: Objects,
        with: Filter,
    },
    /// "Only those creatures can attack this turn." [Rules](combat_docs#onlytheseattack).
    OnlyTheseAttack(Objects),
    /// "Only creatures in the chosen piles can block this turn." [Rules](combat_docs#onlytheseblock).
    OnlyTheseBlock(Objects),
    /// "[Creatures] can only attack alone." [Rules](combat_docs#onlyattacksalone).
    OnlyAttacksAlone(Objects),
    /// "No more than [n] creatures can attack each combat." [Rules](combat_docs#combatlimit).
    CombatLimit {
        attackers: Option<u8>,
        blockers: Option<u8>,
    },
    /// Limit creatures attacking these players. [Rules](combat_docs#attacklimitagainst).
    AttackLimitAgainst(Players, u8),
    /// "Creatures can't attack you unless" they pay for it. [Rules](combat_docs#attackcost).
    AttackCost(ManaCost),
    /// [`Governed::AttackCost`] of {X} generic mana, X the amount as it is when the total cost to
    /// attack is determined. [Rules](combat_docs#attackcostby).
    AttackCostBy(&'static Amount),
    /// "Creatures can't attack you or planeswalkers you control unless their controller pays
    /// [cost] for each of those creatures". [Rules](combat_docs#attackcostwithplaneswalkers).
    AttackCostWithPlaneswalkers(ManaCost),
    /// [`Governed::AttackCostWithPlaneswalkers`] of {X} generic mana, X the amount as it is when
    /// the cost is found: "unless their controller pays {X} for each of those creatures".
    AttackCostWithPlaneswalkersBy(&'static Amount),
    /// "Creatures can't attack unless their controller pays that much for each attacking creature
    /// they control". [Rules](combat_docs#attackcostanywhereby).
    AttackCostAnywhereBy(&'static Amount),
    /// Pay separately for each attacker, by its own counters. [Rules](combat_docs#attacktaxpercounter).
    AttackTaxPerCounter,
    /// "Creatures can't attack planeswalkers you control unless their controller pays" that much
    /// generic mana for each. [Rules](combat_docs#walkerattacktax).
    WalkerAttackTax(u8),
    /// Charge this much life per attacking creature against you or the specified planeswalkers.
    /// [Rules](combat_docs#attacklifecost).
    AttackLifeCost { defended: Objects, life: u8 },
    /// Attack only the nearest remaining opponent in this direction or their planeswalkers.
    /// [Rules](combat_docs#attacknearest).
    AttackNearest(SeatDirection),
    /// "[Creatures] can't attack unless you [pay `cost`]". [Rules](combat_docs#attackcostpart).
    AttackCostPart {
        creatures: Objects,
        cost: &'static CostPart,
    },
    /// "This creature can't attack or block unless you pay this cost".
    /// [Rules](combat_docs#attackorblockcostpart).
    AttackOrBlockCostPart(&'static CostPart),
    /// "Creatures can't block unless their controller pays [cost]". [Rules](combat_docs#blockcost).
    BlockCost(ManaCost),
    /// "These can't block a matching creature unless you pay this cost."
    /// [Rules](combat_docs#blockcostagainst).
    BlockCostAgainst {
        blockers: Objects,
        attackers: &'static Filter,
        cost: &'static CostPart,
    },
    /// "Creatures can't block unless their controller pays that much for each blocking creature they
    /// control", in generic mana. [Rules](combat_docs#blockcostby).
    BlockCostBy(&'static Amount),
    /// "[Objects] can't attack or block unless its controller pays [cost]". [Rules](combat_docs#combatcoston).
    CombatCostOn(Objects, ManaCost),
    /// "These can't attack unless their controller pays this cost." [Rules](combat_docs#attackcoston).
    AttackCostOn(Objects, ManaCost),
    /// [`Governed::CombatCostOn`] of that much generic mana. [Rules](combat_docs#combatcostonby).
    CombatCostOnBy(Objects, &'static Amount),
    /// "You choose how those creatures block". [Rules](combat_docs#chooseblocks).
    ChooseBlocks(Players),
    /// "The attacking player chooses how each creature blocks each combat."
    /// [Rules](combat_docs#attackerchoosesblocks).
    AttackerChoosesBlocks,
    /// "Instead of declaring blockers, each defending player ... divides them into a number of
    /// piles ... Assign each pile ... at random." [Rules](combat_docs#blocksbyrandompiles).
    BlocksByRandomPiles,
    /// "You choose which creatures attack this turn". [Rules](combat_docs#chooseattackers).
    ChooseAttackers(Players),
    /// "You may play [n] additional lands." [Rules](land_docs#extralandplays).
    ExtraLandPlays(u8),
    /// "You can't play lands", with [`When::Never`]. [Rules](land_docs#playlands).
    PlayLands,
    /// "Lands with the chosen name can't be played." [Rules](land_docs#playlandsnamed).
    PlayLandsNamed(Named),
    /// "You may play lands from your graveyard". [Rules](land_docs#playlandsfrom).
    PlayLandsFrom(Zone),
    /// [`Governed::PlayLandsFrom`] for some lands. [Rules](permission_docs#playmatchinglandsfrom).
    PlayMatchingLandsFrom { zone: Zone, lands: Filter },
    /// Exile cards rather than pay life. [Rules](permission_docs#paylifefromlibrary).
    PayLifeFromLibrary,
    /// Matching spells can't be cast from these zones (see CR 601.3).
    CastFromZone { zones: ZoneSet, spells: Filter },
    /// No card in these zones can be played, as a land or a spell (Memory Vessel, CR 701.18b).
    PlayFromZone { zones: ZoneSet },
    /// Matching cards in these zones can't enter the battlefield (see CR 101.2).
    EnterFromZone { objects: Filter, from: ZoneSet },
    /// "[Objects] attacks [player] if able." [Rules](combat_docs#attacksplayerifable).
    AttacksPlayerIfAble(Objects),
    /// This attacks an opponent with the most life if able. [Rules](combat_docs#attackhighestlifeopponent).
    AttackHighestLifeOpponent,
    /// The first objects must attack the second if able. [Rules](combat_docs#attackspermanentifable).
    AttacksPermanentIfAble(Objects, Objects),
    /// The players' creatures attack this permanent if able ([rules](combat_docs#playerscreaturesattackpermanentifable)).
    PlayersCreaturesAttackPermanentIfAble(Objects),
    /// The players' creatures attack you if able ([rules](combat_docs#playerscreaturesattackyouifable)).
    PlayersCreaturesAttackYouIfAble,
    /// The creatures of each of these two players attack the other one each combat if able
    /// ([rules](combat_docs#attackeachother)).
    AttackEachOther,
    /// "Each creature attacks each combat if able and attacks a player other than you if
    /// able": two requirements of each creature a filter accepts, whoever controls it.
    /// [Rules](combat_docs#attacksothersifable).
    AttacksOthersIfAble(Objects),
    /// Each affected player must attack the source's controller or a planeswalker they control with
    /// at least one creature each combat if able. [Rules](combat_docs#mustattackyouorplaneswalkers).
    MustAttackYouOrPlaneswalkers,
    /// The affected player must attack with at least one creature if able.
    /// [Rules](combat_docs#atleastoneattacker).
    AtLeastOneAttacker,
    /// If one creature attacks, all do if able. [Rules](combat_docs#allattackifanydoes).
    AllAttackIfAnyDoes,
    /// If one of these attacks, all of them do if able. [Rules](combat_docs#allattackifanymatchingdoes).
    AllAttackIfAnyMatchingDoes(Filter),
    /// "If this creature attacks, all creatures these players control attack if able".
    /// [Rules](combat_docs#allattackifthisdoes).
    AllAttackIfThisDoes,
    /// "If a creature you control attacks, [these] also attack if able". [Rules](combat_docs#attacksifothersattack).
    AttacksIfOthersAttack(Objects),
    /// Cast these from a library's top. [Rules](permission_docs#castfromlibrarytop).
    CastFromLibraryTop { spells: Filter, pay_life: bool },
    /// One such cast each turn. [Rules](permission_docs#castfromlibrarytoponceeachturn).
    CastFromLibraryTopOnceEachTurn { spells: Filter },
    /// One such land play or cast each turn. [Rules](library_docs#playfromlibrarytoponceeachturn).
    PlayFromLibraryTopOnceEachTurn { cards: Filter },
    /// "You may cast [filter] spells from the top of your library by [paying `parts`] in addition to
    /// paying their other costs". [Rules](land_docs#castfromlibrarytopwithparts).
    CastFromLibraryTopWithParts {
        spells: Filter,
        parts: &'static [CostPart],
    },
    /// "If you cast a creature spell this way, it gains haste". [Rules](land_docs#castfromlibrarytopwithhaste).
    CastFromLibraryTopWithHaste(Filter),
    /// "You may cast [filter] spells from the top of your library. If you cast a creature spell this
    /// way, that creature enters with an additional [kind] counter on it." ([rules](library_docs#casttopwithcounter)).
    CastTopWithCounter {
        spells: Filter,
        counter: CounterKind,
    },
    /// "The top card of your library has plot." [Rules](permission_docs#plotfromlibrarytop).
    PlotFromLibraryTop,
    /// Looking at and playing that top card: [`crate::phrases::PLAY_TOP_OF_THEIR_LIBRARY`] has its rules.
    PlayOpponentLibraryTop { opponent: Players, any_color: bool },
    /// "You may play lands and cast spells from [opponent]'s hand". [Rules](opponent_docs#playfromhandof).
    PlayFromHandOf { opponent: Players },
    /// "You may play lands and cast spells from other players' graveyards as though those cards were
    /// in your graveyard." [Rules](land_docs#playothergraveyardsasyours).
    PlayOtherGraveyardsAsYours,
    /// Cast these from your graveyard. [Rules](permission_docs#castfromgraveyard).
    CastFromGraveyard {
        spells: Filter,
        parts: &'static [CostPart],
        enters_with: Option<CounterKind>,
    },
    /// "[Cards] in your graveyard have [keyword cost]. You may cast [those] spells from your graveyard
    /// using their [keyword] abilities." ([rules](graveyard_docs#graveyardkeyed)).
    GraveyardKeyed {
        cards: Filter,
        keyword: CostKeyword,
        cost: ManaCost,
    },
    /// One such cast, this turn. [Rules](permission_docs#castoncefromgraveyard).
    CastOnceFromGraveyard {
        spells: Filter,
        enters_with: Option<CounterKind>,
        changed: &'static [super::Modification],
    },
    /// Cast matching spells from your graveyard and exile them instead of returning them there.
    CastFromOwnGraveyardExiling(Filter),
    /// The same, for the top card of your graveyard only.
    /// [Rules](permission_docs#casttopofowngraveyardexiling).
    CastTopOfOwnGraveyardExiling(Filter),
    /// Cast matching spells from your graveyard by paying life equal to their mana value rather
    /// than paying their mana cost (see CR 601.2f, CR 118.9).
    CastFromGraveyardForLife(Filter),
    /// Cast matching spells from any graveyard. [Rules](permission_docs#castfromanygraveyard).
    CastFromAnyGraveyard {
        spells: Filter,
        exiled_instead: bool,
    },
    /// Blocking these creatures, which "can't be blocked". [Rules](combat_docs#beblocked).
    BeBlocked(Objects),
    /// "[Blockers] block [attackers] this combat if able." [Rules](combat_docs#blocksifable).
    BlocksIfAble {
        blockers: Objects,
        attackers: Objects,
    },
    /// These assign combat damage as `by` says. [Rules](combat_docs#assignscombatdamage).
    AssignsCombatDamage { creatures: Objects, by: Assigns },
    /// These station as [`Assigns::Toughness`] says. [Rules](crewing_docs#stationswith).
    StationsWith { creatures: Objects, by: Assigns },
    /// This creature stations Spacecraft as though its power were `factor` times as great.
    /// [Rules](crewing_docs#stationswithpowertimes).
    StationsWithPowerTimes { creatures: Objects, factor: u8 },
    /// These saddle and crew as [`CrewPower`] says. [Rules](crewing_docs#crewswith).
    CrewsWith { creatures: Objects, by: CrewPower },
    /// "This creature can't attack or block." [Rules](combat_docs#attackorblock).
    AttackOrBlock(Objects),
    /// The "legend rule" for these permanents (see CR 704.5j). [Rules](removal_docs#legendrule).
    LegendRule(Objects),
    /// Removing damage in the cleanup step. [Rules](removal_docs#removedamageincleanup).
    RemoveDamageInCleanup(Objects),
    /// Sacrificing these permanents. [Rules](removal_docs#besacrificed).
    BeSacrificed(Objects),
    /// Regenerating these permanents. [Rules](removal_docs#regenerate).
    Regenerate(Objects),
    /// Becoming suspected (see CR 701.60a). [Rules](turning_docs#becomesuspected).
    BecomeSuspected(Objects),
    /// Crewing Vehicles with these creatures (see CR 702.122a). [Rules](turning_docs#crew).
    Crew(Objects),
    /// Turning these permanents face up. [Rules](turning_docs#turnfaceup).
    TurnFaceUp(Objects),
    /// Transforming these permanents. [Rules](turning_docs#transform).
    Transform(Objects),
    /// "The Aetherspark can't be attacked." [Rules](combat_docs#beattacked).
    BeAttacked(Objects),
    /// "Attacking doesn't cause creatures you control to tap this combat if Johan is untapped."
    /// [Rules](combat_docs#attackingdoesnttap).
    AttackingDoesntTap {
        creatures: Objects,
        while_untapped: Objects,
    },
    /// "They can't attack you or planeswalkers you control this turn.": no creature can be declared
    /// attacking the player this applies to or a planeswalker they control.
    /// [Rules](combat_docs#beattackedwithplaneswalkers).
    BeAttackedWithPlaneswalkers,
    /// "Creatures can't attack Jaces." [Rules](combat_docs#cantattackmatchingplaneswalkers).
    CantAttackMatchingPlaneswalkers {
        attackers: Players,
        subtype: crate::Subtype,
    },
    /// "Creatures can't attack you", or "a player" of whom a condition holds.
    /// [Rules](combat_docs#playerbeattacked).
    PlayerBeAttacked,
    /// "You can't attack that player this turn." [Rules](combat_docs#attackplayer).
    AttackPlayer(Players),
    /// "That ability triggers an additional time." [Rules](ability_docs#triggersagain).
    TriggersAgain {
        sources: TriggerSources,
        cause: TriggerCause,
        spells: bool,
        another: bool,
    },
    /// Permanents entering cause no triggers. [Rules](trigger_docs#enteringcausesnotriggers).
    EnteringCausesNoTriggers(Filter),
    /// Creatures dying cause no triggers. [Rules](trigger_docs#dyingcausesnotriggers).
    DyingCausesNoTriggers(Filter),
    /// "Permanents entering don't cause abilities of permanents your opponents control to
    /// trigger." [Rules](trigger_docs#enteringcausesnotriggersof).
    EnteringCausesNoTriggersOf { entering: Filter, sources: Filter },
    /// What [`PermanentRule`] says of these permanents, for "you", with [`When::AsUsual`].
    OfPermanents {
        permanents: Objects,
        rule: PermanentRule,
    },
    /// "You can't get additional poison counters this turn." [Rules](ability_docs#getcounters).
    GetCounters(CounterKind),
    /// Getting counters of any kind: "That player can't get counters for as long as ...".
    GetAnyCounters,
    /// Prohibit removing this kind of counter on these permanents (see [CR 122.1]).
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    RemoveCounters { on: Objects, kind: CounterKind },
    /// "You may cast cards exiled with this creature." [Rules](exile_docs#castexiledwiththis).
    CastExiledWithThis {
        flash: bool,
        any_mana: bool,
        lands: bool,
        pay_life: bool,
    },
    /// "You may play cards exiled with this Class." [Rules](permission_docs#playexiledwiththis).
    PlayExiledWithThis,
    /// "Play cards exiled with this. Spells cast this way cost {N} less". [Rules](exile_docs#playexiledwiththisforless).
    PlayExiledWithThisForLess(u8),
    /// "You may play a card exiled with this": one card, ending the resolved permission once played.
    /// [Rules](exile_docs#playoneexiledwiththis).
    PlayOneExiledWithThis,
    /// "You may play cards you own exiled with this." [Rules](exile_docs#playownedexiledwiththis).
    PlayOwnedExiledWithThis,
    /// "For each nonland card type, you may cast a spell of that type from among these exiled
    /// cards without paying its mana cost": one free spell per nonland card type from this exile
    /// group. [Rules](exile_docs#castoncepertype).
    CastOncePerType(Objects),
    /// "Each player may play the cards they exiled with this". [Rules](exile_docs#playownexiledwiththis).
    PlayOwnExiledWithThis,
    /// The same, of cards they exiled with it this turn. [Rules](exile_docs#playownexiledthisturn).
    PlayOwnExiledThisTurn,
    /// "On their turn each player may cast one linked card they do not own, spending mana of any
    /// type." [Rules](exile_docs#oneforeigncastfromlinkedexile).
    OneForeignCastFromLinkedExile,
    /// "On their turn each player may play one linked card, spending mana as though it were mana of any
    /// color." [Rules](exile_docs#linkedplayonownturn).
    LinkedPlayOnOwnTurn,
    /// "You may look at cards exiled with this creature." [Rules](exile_docs#lookatexiledwiththis).
    LookAtExiledWithThis,
    /// "You may cast [spells] from among cards you own exiled with this creature."
    /// [Rules](exile_docs#castownedexiledwiththis).
    CastOwnedExiledWithThis {
        spells: Filter,
        enters_with: Option<(CounterKind, u8)>,
    },
    /// "Once during each of your turns, you may play a land or cast a spell from among the cards
    /// exiled with this permanent without paying its mana cost." [Rules](exile_docs#playexiledfreeonceonyourturn).
    PlayExiledFreeOnceOnYourTurn,
    /// Cast matching linked cards within turn, owner, value and cost limits. [Rules](exile_docs#linkedcast).
    LinkedCast(&'static LinkedCast),
    /// "You may play lands" and one spell each turn from among them. [Rules](exile_docs#playlinkedonespellperturn).
    PlayLinkedOneSpellPerTurn,
    /// "You may play cards you don't own with stash counters on them from exile". [Rules](exile_docs#playfromexile).
    PlayFromExile { cards: Filter, any_mana: bool },
    /// "You may cast spells from among cards in exile your opponents own". [Rules](exile_docs#castfromexile).
    CastFromExile {
        cards: Filter,
        snow_as_any_color: bool,
    },
    /// "Once each turn, you may play a card from exile with a collection counter on it if it was
    /// exiled by an ability you controlled". [Rules](exile_docs#playfromexileonceeachturn).
    PlayFromExileOnceEachTurn { cards: Filter, any_color: bool },
    /// "You may play lands and cast noncreature spells from among cards you exiled that have fetch
    /// counters on them, and you may spend mana as though it were mana of any color to cast those
    /// spells". [Rules](exile_docs#playfromyourexile).
    PlayFromYourExile { cards: Filter, spells: Filter },
    /// Umbra armor, of the Aura with the ability. [Rules](keyword_docs#umbraarmor).
    UmbraArmor(Objects),
    /// "Players can't untap more than [limit] matching permanents during their untap steps" (see CR 502.3).
    UntapAtMost { permanents: Filter, limit: u8 },
    /// "Each player chooses [a type] during their untap step". [Rules](step_docs#untaponlychosentype).
    UntapOnlyChosenType(&'static [crate::Types]),
    /// Hexproof on the permanents the expression names. [Rules](opponent_docs#ignorehexproof).
    IgnoreHexproof(Objects),
    /// These can be the target of spells and abilities these players control as though they didn't
    /// have shroud. [Rules](opponent_docs#ignoreshroud).
    IgnoreShroud(Objects),
    /// These can't be enchanted. Auras already attached stay. [Rules](opponent_docs#becomeenchanted).
    BecomeEnchanted(Objects),
    /// These players can't gain control of these. [Rules](opponent_docs#gaincontrol).
    GainControl(Objects),
    /// The triggering of the ward abilities of the permanents. [Rules](opponent_docs#triggerward).
    TriggerWard(Objects),
    /// "X can't be greater than [amount]", of a spell's own X. [Rules](cost_docs#spellxatmost).
    SpellXAtMost(&'static Amount),
    /// "X is [amount] as you cast this spell." [Rules](cost_docs#spellxis).
    SpellXIs(&'static Amount),
    /// What this spell can't target as it is cast. [Rules](opponent_docs#canttargetwhencasting).
    CantTargetWhenCasting(Filter),
    /// "It can't phase in for as long as you control this.", "Permanents can't phase in." (CR 502.1).
    CantPhaseIn(Objects),
    /// These permanents can't become untapped. [Rules](ability_docs#cantuntap).
    CantUntap(Objects),
    /// "You have protection from [quality]" ([CR 702.16a]), for a quality [`PlayerRules`] lacks.
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    PlayerProtection(super::Protection),
    /// "Loyalty abilities cost an additional [+N]." [Rules](loyalty_docs#loyaltycosts).
    LoyaltyCosts(i8),
    /// This many more loyalty activations. [Rules](loyalty_docs#extraloyaltyactivations).
    ExtraLoyaltyActivations(u8),
    /// Each power-up ability of a permanent you control can be activated this many more times
    /// (see CR 702.193a).
    ExtraPowerUpActivations(u8),
    /// "Your devotion to each color and each combination of colors is increased by N" (see CR 700.5).
    ExtraDevotion(u32),
    /// Spells and abilities opponents control can't cause their controller to search their library ([rules](opponent_docs#cantsearchlibrarybyopponents)).
    CantSearchLibraryByOpponents,
    /// "Players can't search libraries" ([rules](opponent_docs#searchlibraries)).
    SearchLibraries,
    /// Control each affected player only while they search. Exile what they find and give this
    /// effect's controller permission to play it with flexible color.
    ControlSearchAndExileFound,
    /// The permanent whose effect a player ignores ([rules](opponent_docs#ignored)).
    Ignored,
    /// The effect on a permanent that a player may pay this to end ([rules](opponent_docs#endedfor)).
    EndedFor(ManaCost),
    /// Spells and abilities opponents control can't cause you to discard or sacrifice ([rules](opponent_docs#cantcausediscardorsacrifice)).
    CantCauseDiscardOrSacrifice,
    /// Spells and abilities opponents control can't cause you to sacrifice permanents ([rules](opponent_docs#cantcausesacrifice)).
    CantCauseSacrifice,
    /// "Triggered abilities you control can't cause you to sacrifice or exile creature tokens you control." ([rules](trigger_docs#protecttokensfromowntriggers)).
    ProtectTokensFromOwnTriggers,
    /// Matching objects on the battlefield or in graveyards can't be targeted by opponents' spells or abilities ([rules](opponent_docs#cantbetargetedbyopponents)).
    CantBeTargetedByOpponents(Objects),
    /// Objects can't be the targets of matching spells your opponents control ([rules](opponent_docs#cantbetargetedbyopponentsspells)).
    CantBeTargetedByOpponentsSpells { objects: Objects, spells: Filter },
    /// The same of abilities from matching sources your opponents control ([rules](opponent_docs#cantbetargetedbyopponentsabilities)).
    CantBeTargetedByOpponentsAbilities { objects: Objects, sources: Filter },
    /// Objects can't be the targets of matching spells, whoever controls them ([rules](opponent_docs#cantbetargetedbyspells)).
    CantBeTargetedBySpells { objects: Objects, spells: Filter },
    /// Objects can't be the targets of spells or abilities that can target only what the filter accepts
    /// ([rules](opponent_docs#cantbetargetedbyonly)).
    CantBeTargetedByOnly(Objects, &'static Filter),
    /// A source matching the filter cannot target these objects ([rules](opponent_docs#targetedbysource)).
    TargetedBySource(Objects, Filter),
    /// The affected players can't target these objects with abilities they control ([rules](opponent_docs#canttargetwithabilities)).
    CantTargetWithAbilities(Objects),
    /// The affected players must choose at least one of these objects as a target if able ([rules](opponent_docs#musttarget)).
    MustTarget(Objects),
    /// Opponents and their permanents with hexproof can be targeted by your spells and abilities as though they didn't have hexproof ([rules](opponent_docs#ignoreopponenthexproof)).
    IgnoreOpponentHexproof,
    /// Ignore opponents' hexproof and that of matching permanents they control when this rule's controller chooses targets ([rules](opponent_docs#ignoreopponenthexprooffor)).
    IgnoreOpponentHexproofFor(Filter),
    /// "All morph costs cost {N} more." ([rules](turning_docs#morphcost)).
    MorphCost(ManaCost),
    /// "Creatures in each sector can be blocked only by creatures in the same sector" (see CR 702.158e).
    BlockSameSector,
    /// "Players can't cycle cards." ([rules](turning_docs#cyclecards)).
    CycleCards,
    /// "You may pay {0} rather than pay the echo cost for permanents you control." ([rules](keyword_docs#echocostzero)).
    EchoCostZero,
    /// "While voting, you may vote an additional time." ([rules](keyword_docs#mayvoteagain)).
    MayVoteAgain,
    /// "You choose how each player votes this turn." ([rules](keyword_docs#choosevotes)).
    ChooseVotes,
    /// "As you cascade, you may put a land card from among the exiled cards onto the battlefield tapped." ([rules](land_docs#landduringcascade)).
    LandDuringCascade,
    /// "Effects from spells named [name] count it as a card named [name]." ([rules](graveyard_docs#countedasnamedbyspell)).
    CountedAsNamedBySpell {
        counted_as: &'static str,
        by_spell: &'static str,
    },
    /// "You may cast a creature spell from that player's graveyard this turn, and you may spend mana as though it were mana of any color to cast that spell." ([rules](permission_docs#castoncefromgraveyardof)).
    CastOnceFromGraveyardOf { player: Players, filter: Filter },
}
