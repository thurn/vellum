//! What a rule change governs ([`Governed`]): one variant for each thing it can say.

use super::{
    AbilitySources, Assigns, BlockedBy, CrewPower, EquipRule, FirstKeyword, HandSize, LinkedCast,
    Named, PermanentRule, PlayerRules, SeatDirection, SpellCost, TriggerCause, TriggerSources,
};
#[cfg(doc)]
use super::{RuleChange, When};
use crate::characteristics::Keywords;
use crate::cost::{CostKeyword, CostPart};
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::mana::{ManaColor, ManaCost};
use crate::{CounterKind, GrantIx, Zone, ZoneSet};

/// What a [`RuleChange`] governs the timing of.
///
/// The rules of each variant are the section of its name in one of the `*_docs` modules beside
/// this one, which are named for their subjects, such as `attack_docs` and `cost_docs`.
#[derive(Clone, Copy, Debug)]
pub enum Governed {
    CastSpells(Filter),
    SpellCap {
        spells: Filter,
        limit: u8,
    },
    MoreSpellsThisTurn(u8),
    VentureCap(u8),
    CastNamed(Named),
    TakeStep(crate::TurnStep),
    TakePhase(crate::TurnPhase),
    ActivateLoyaltyAbilities(Objects),
    Block(Objects),
    UntapInUntapStep(Objects),
    UntapDuringUntapStepOf {
        objects: Objects,
        players: Players,
    },
    DrawDuringDrawStepOf(Players),
    TargetGraveyardCards,
    TargetWithSpellsOrActivated,
    BlockAnyNumber(Objects),
    BlockAdditional(Objects, u8),
    BlockAdditionalAmount(Objects, &'static Amount),
    BlockThoughTapped(Objects),
    PayManaValueInstead(Filter),
    Attack(Objects),
    AttackYouOrYourPlaneswalkers(Objects),
    AttackYouOrYourPermanents(Objects),
    AttackPlayersOrPlaneswalkers(Objects, Players),
    AttackYou(Objects),
    AttackItsOwner(Objects),
    AttackItsOwnerOrPlaneswalkers(Objects),
    CannotRepeatDefender,
    ActivateAbilities {
        sources: AbilitySources,
        mana_abilities: bool,
    },
    ActivateAbilitiesOf(Objects),
    ActivateAbilitiesExceptManaAndLoyalty(AbilitySources),
    ActivateTapAbilities(AbilitySources),
    Counter(Objects),
    CounterBy {
        objects: Objects,
        by: Filter,
    },
    CounterAny,
    PreventDamage {
        combat_only: bool,
    },
    PreventDamageBy {
        combat_only: bool,
        source: Filter,
    },
    DamageSourceIsColorless(Filter),
    SpellCosts {
        spells: Filter,
        change: SpellCost,
        nth: Option<u8>,
    },
    AbilityCosts(crate::continuous::AbilityCost),
    AbilityCostsBy {
        cost: crate::continuous::AbilityCost,
        less: &'static Amount,
    },
    AbilityCostPart {
        cost: crate::continuous::AbilityCost,
        part: &'static CostPart,
    },
    UnlockCosts(SpellCost),
    AlternativeCost {
        spells: Filter,
        from: Option<crate::ids::Zone>,
        cost: Option<ManaCost>,
        parts: &'static [CostPart],
        nth: Option<u8>,
        own_turn: bool,
        once_each_turn: bool,
    },
    KeyedCost {
        spells: Filter,
        keyword: CostKeyword,
        cost: ManaCost,
    },
    GrantWarp {
        cards: Filter,
        cost: ManaCost,
    },
    CastFreeOnceEachTurn {
        spells: Filter,
        from: ZoneSet,
    },
    LifeForManaValueOnce {
        spells: Filter,
        from: ZoneSet,
    },
    CollectEvidenceInstead {
        spells: Filter,
        evidence: u8,
    },
    GrantPayment {
        spells: Filter,
        keyword: Keywords,
    },
    GrantCastAbility {
        spells: Filter,
        grant: GrantIx,
    },
    GrantFirstCastAbility {
        spells: Filter,
        grant: GrantIx,
    },
    GrantFirstCastKeyword {
        spells: Filter,
        keyword: FirstKeyword,
    },
    LifeForMana(ManaColor),
    PayLifeForMana {
        life: u8,
        color: ManaColor,
    },
    LifeForLess {
        spells: Filter,
        color: ManaColor,
    },
    PayLifeToCastOrActivate,
    ForbidManaLifeAndNonlandSacrifice,
    ForbidLifeAndCreatureSacrifice,
    ManaAbilitiesCostLife {
        of: Objects,
        life: u8,
    },
    GrantEmerge {
        spells: Filter,
    },
    GrantMadness(Filter),
    GrantRebound(Filter),
    GrantSplitSecond(Filter),
    GrantConspire(Filter),
    GrantConspireFrom {
        spells: Filter,
        from: ZoneSet,
    },
    GrantCasualty {
        spells: Filter,
        minimum: u8,
    },
    GrantEvoke {
        filter: Filter,
        from: Zone,
        cost: ManaCost,
    },
    GrantOffspring {
        spells: Filter,
        cost: ManaCost,
    },
    GrantStickerKicker {
        spells: Filter,
        cost: ManaCost,
    },
    GrantBlitzAtManaCost(Filter),
    PayMoreForCounters {
        spells: Filter,
        counter: CounterKind,
    },
    GrantReplicate(Filter),
    GrantReplicateCost {
        spells: Filter,
        cost: ManaCost,
    },
    Player(PlayerRules),
    MaximumHandSize(HandSize),
    SpendAsAnyColor(Filter),
    TapOthersLandsForMana,
    SpendAnyTypeToActivate(Objects),
    SpendColorAsAnyColor(crate::ManaColor, Objects),
    Equip(EquipRule),
    SpendAnyTypeToCast(Filter),
    /// "For one spell this turn, you may spend mana as though it were mana of any type to pay that
    /// spell's mana cost." [Rules](mana_docs#spendanytypeforonespell).
    SpendAnyTypeForOneSpell,
    SpendAsAnyColorToCast(Filter),
    SpendAsAnyColorForAnything,
    SpendOnlyAs {
        color: crate::ManaColor,
    },
    SpendColorAsColor {
        from: crate::ManaColor,
        to: crate::ManaColor,
    },
    MustBlock(Objects),
    MustBeBlocked(Objects),
    RequireBlock {
        attackers: Objects,
        blockers: &'static Objects,
    },
    MustBlockBy {
        attackers: Objects,
        blockers: &'static Filter,
    },
    BlockedBy {
        attackers: Objects,
        by: BlockedBy,
    },
    BlocksOnly {
        blockers: Objects,
        attackers: &'static Filter,
    },
    ReachAgainst(Objects, &'static Filter),
    BlocksShadow(Objects),
    BlocksAsThoughShadow(Objects),
    BlockDespiteLandwalk(Objects),
    BlockDespite(Keywords),
    AttackDespiteDefender(Objects),
    AttackDespiteDefenderAgainst(Players),
    AttackAsThoughHasty {
        creatures: Objects,
        defenders: Option<Players>,
    },
    MustAttack(Objects),
    BlocksAnyIfAble(Objects),
    Goaded,
    GoadedMatching(Objects),
    Alone {
        attack: bool,
        block: bool,
        creatures: Objects,
    },
    UnlessGreaterPower {
        attack: bool,
        block: bool,
        creatures: Objects,
    },
    UnlessOthers {
        attack: bool,
        block: bool,
        creatures: Objects,
        others: u8,
    },
    UnlessAlso {
        attack: bool,
        block: bool,
        creatures: Objects,
        with: Filter,
    },
    OnlyTheseAttack(Objects),
    OnlyTheseBlock(Objects),
    OnlyAttacksAlone(Objects),
    CombatLimit {
        attackers: Option<u8>,
        blockers: Option<u8>,
    },
    AttackLimitAgainst(Players, u8),
    AttackCost(ManaCost),
    AttackCostBy(&'static Amount),
    AttackCostWithPlaneswalkers(ManaCost),
    AttackCostWithPlaneswalkersBy(&'static Amount),
    AttackCostAnywhereBy(&'static Amount),
    AttackTaxPerCounter,
    WalkerAttackTax(u8),
    AttackLifeCost {
        defended: Objects,
        life: u8,
    },
    AttackNearest(SeatDirection),
    AttackCostPart {
        creatures: Objects,
        cost: &'static CostPart,
    },
    AttackOrBlockCostPart(&'static CostPart),
    BlockCost(ManaCost),
    BlockCostAgainst {
        blockers: Objects,
        attackers: &'static Filter,
        cost: &'static CostPart,
    },
    BlockCostBy(&'static Amount),
    CombatCostOn(Objects, ManaCost),
    AttackCostOn(Objects, ManaCost),
    CombatCostOnBy(Objects, &'static Amount),
    ChooseBlocks(Players),
    AttackerChoosesBlocks,
    BlocksByRandomPiles,
    ChooseAttackers(Players),
    ExtraLandPlays(u8),
    PlayLands,
    PlayLandsNamed(Named),
    PlayMatchingLands(&'static Filter),
    PlayLandsFrom(Zone),
    PlayMatchingLandsFrom {
        zone: Zone,
        lands: Filter,
    },
    PayLifeFromLibrary,
    CastFromZone {
        zones: ZoneSet,
        spells: Filter,
    },
    PlayFromZone {
        zones: ZoneSet,
    },
    EnterFromZone {
        objects: Filter,
        from: ZoneSet,
    },
    Enter(Filter),
    AttacksPlayerIfAble(Objects),
    AttackHighestLifeOpponent,
    AttacksPermanentIfAble(Objects, Objects),
    PlayersCreaturesAttackPermanentIfAble(Objects),
    PlayersCreaturesAttackYouIfAble,
    AttackEachOther,
    AttacksOthersIfAble(Objects),
    MustAttackYouOrPlaneswalkers,
    AtLeastOneAttacker,
    AllAttackIfAnyDoes,
    AllAttackIfAnyMatchingDoes(Filter),
    AllAttackIfThisDoes,
    AttacksIfOthersAttack(Objects),
    CastFromLibraryTop {
        spells: Filter,
        pay_life: bool,
    },
    CastFromLibraryTopOnceEachTurn {
        spells: Filter,
    },
    PlayFromLibraryTopOnceEachTurn {
        cards: Filter,
    },
    CastFromLibraryTopWithParts {
        spells: Filter,
        parts: &'static [CostPart],
    },
    CastFromLibraryTopWithHaste(Filter),
    CastTopWithCounter {
        spells: Filter,
        counter: CounterKind,
    },
    PlotFromLibraryTop,
    PlayOpponentLibraryTop {
        opponent: Players,
        any_color: bool,
    },
    PlayFromHandOf {
        opponent: Players,
    },
    PlayOtherGraveyardsAsYours,
    CastFromGraveyard {
        spells: Filter,
        parts: &'static [CostPart],
        enters_with: Option<CounterKind>,
    },
    GraveyardKeyed {
        cards: Filter,
        keyword: CostKeyword,
        cost: ManaCost,
    },
    CastOnceFromGraveyard {
        spells: Filter,
        enters_with: Option<CounterKind>,
        changed: &'static [crate::continuous::Modification],
    },
    CastFromOwnGraveyardExiling(Filter),
    CastTopOfOwnGraveyardExiling(Filter),
    CastFromGraveyardForLife(Filter),
    CastFromAnyGraveyard {
        spells: Filter,
        exiled_instead: bool,
    },
    BeBlocked(Objects),
    BlocksIfAble {
        blockers: Objects,
        attackers: Objects,
    },
    AssignsCombatDamage {
        creatures: Objects,
        by: Assigns,
    },
    StationsWith {
        creatures: Objects,
        by: Assigns,
    },
    StationsWithPowerTimes {
        creatures: Objects,
        factor: u8,
    },
    CrewsWith {
        creatures: Objects,
        by: CrewPower,
    },
    AttackOrBlock(Objects),
    LegendRule(Objects),
    RemoveDamageInCleanup(Objects),
    BeSacrificed(Objects),
    Regenerate(Objects),
    /// "Damage that would be dealt to [the permanents] can't be prevented or dealt instead to another
    /// permanent or player", with [`crate::When::Never`] ([CR 615.12]): "Some effects state that
    /// damage “can't be prevented.” If unpreventable damage would be dealt, any applicable prevention
    /// effects are still applied to it." It is about damage to them only, whoever deals it, and
    /// protection prevents none of it either. Whippoorwill.
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    PreventOrRedirectDamageTo(Objects),
    BecomeSuspected(Objects),
    Crew(Objects),
    TurnFaceUp(Objects),
    Transform(Objects),
    BeAttacked(Objects),
    AttackingDoesntTap {
        creatures: Objects,
        while_untapped: Objects,
    },
    BeAttackedWithPlaneswalkers,
    CantAttackMatchingPlaneswalkers {
        attackers: Players,
        subtype: crate::Subtype,
    },
    PlayerBeAttacked,
    AttackPlayer(Players),
    TriggersAgain {
        sources: TriggerSources,
        cause: TriggerCause,
        spells: bool,
        another: bool,
    },
    EnteringCausesNoTriggers(Filter),
    DyingCausesNoTriggers(Filter),
    EnteringCausesNoTriggersOf {
        entering: Filter,
        sources: Filter,
    },
    OfPermanents {
        permanents: Objects,
        rule: PermanentRule,
    },
    GetCounters(CounterKind),
    GetAnyCounters,
    RemoveCounters {
        on: Objects,
        kind: CounterKind,
    },
    CastExiledWithThis {
        flash: bool,
        any_mana: bool,
        lands: bool,
        pay_life: bool,
    },
    PlayExiledWithThis,
    PlayExiledWithThisForLess(u8),
    PlayOneExiledWithThis,
    CastOneExiledWithThis(Filter),
    PlayOwnedExiledWithThis,
    CastOncePerType(Objects),
    PlayOwnExiledWithThis,
    PlayOwnExiledThisTurn,
    OneForeignCastFromLinkedExile,
    LinkedPlayOnOwnTurn,
    LookAtExiledWithThis,
    CastOwnedExiledWithThis {
        spells: Filter,
        enters_with: Option<(CounterKind, u8)>,
    },
    PlayExiledFreeOnceOnYourTurn,
    LinkedCast(&'static LinkedCast),
    PlayLinkedOneSpellPerTurn,
    PlayFromExile {
        cards: Filter,
        any_mana: bool,
    },
    CastFromExile {
        cards: Filter,
        snow_as_any_color: bool,
    },
    PlayFromExileOnceEachTurn {
        cards: Filter,
        any_color: bool,
    },
    PlayFromYourExile {
        cards: Filter,
        spells: Filter,
    },
    UmbraArmor(Objects),
    UntapAtMost {
        permanents: Filter,
        limit: u8,
    },
    UntapOnlyChosenType(&'static [crate::Types]),
    IgnoreHexproof(Objects),
    IgnoreShroud(Objects),
    BecomeEnchanted(Objects),
    GainControl(Objects),
    TriggerWard(Objects),
    SpellXAtMost(&'static Amount),
    SpellXIs(&'static Amount),
    CantTargetWhenCasting(Filter),
    CantPhaseIn(Objects),
    /// "Until your next upkeep, this creature can't phase out", for any reason (CR 702.26a).
    CantPhaseOut(Objects),
    CantUntap(Objects),
    PlayerProtection(crate::continuous::Protection),
    LoyaltyCosts(i8),
    ExtraLoyaltyActivations(u8),
    ExtraPowerUpActivations(u8),
    ExtraDevotion(u32),
    CantSearchLibraryByOpponents,
    SearchLibraries,
    ControlSearchAndExileFound,
    Ignored,
    EndedFor(ManaCost),
    CantCauseDiscardOrSacrifice,
    CantCauseSacrifice,
    ProtectTokensFromOwnTriggers,
    CantBeTargetedByOpponents(Objects),
    CantBeTargetedByOpponentsSpells {
        objects: Objects,
        spells: Filter,
    },
    CantBeTargetedByOpponentsAbilities {
        objects: Objects,
        sources: Filter,
    },
    CantBeTargetedByAbilities {
        objects: Objects,
        sources: &'static Filter,
    },
    CantBeTargetedBySpells {
        objects: Objects,
        spells: Filter,
    },
    CantBeTargetedByOnly(Objects, &'static Filter),
    TargetedBySource(Objects, Filter),
    CantTargetWithAbilities(Objects),
    MustTarget(Objects),
    IgnoreOpponentHexproof,
    IgnoreOpponentHexproofFor(Filter),
    MorphCost(ManaCost),
    BlockSameSector,
    CycleCards,
    EchoCostZero,
    MayVoteAgain,
    /// "While voting, you get an additional vote." ([rules](keyword_docs#votesagain)).
    VotesAgain,
    ChooseVotes,
    LandDuringCascade,
    CountedAsNamedBySpell {
        counted_as: &'static str,
        by_spell: &'static str,
    },
    CastOnceFromGraveyardOf {
        player: Players,
        filter: Filter,
    },
}
