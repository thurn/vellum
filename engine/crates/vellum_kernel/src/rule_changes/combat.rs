//! The combat requirements, restrictions, and costs to attack and to block, a game's cards may
//! say, and the shapes of them the combat declarations can check (see [CR 508.1c], see
//! [CR 508.1d], see [CR 509.1b], see [CR 509.1c]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Classifies combat rule changes described by card definitions.

use vellum_card::{BlockedBy, Filter, Governed, Node, Objects, Players, RuleChange, When, Zone};

use super::filters::{of_a_permanent, of_a_permanent_or_the_chosen_type};
use super::{RuleKind, Unchecked};

/// Whether `players` is allowed on a `Governed::CastSpells` rule with `when`. A resolving effect may
/// ban its target's owner or controller from casting: "Counter target spell. Its controller can't
/// cast spells this turn."
pub(super) const fn cast_spells_players_allowed(
    players: Players,
    when: When,
    supported_players: bool,
) -> bool {
    let named = matches!(
        players,
        Players::Target(_) | Players::ThatPlayer | Players::DamagedThisWay
    ) || matches!(when, When::Never)
        && matches!(
            players,
            Players::OwnerOf(Objects::Target(_)) | Players::ControllerOf(Objects::Target(_))
        );
    let attackers = matches!(when, When::Never)
        && matches!(
            players,
            Players::OpponentsWhoAttackedYou
                | Players::OpponentsWho(_)
                | Players::OpponentsControllingMore(_)
                | Players::DefendingPlayer
        );
    supported_players || named || attackers
}

/// Classifies `Governed::Attack(Objects::All { zone: Zone::Battlefield, .. })` with
/// `When::Never`: "you" gives [`RuleKind::CreaturesCantAttack`], and other supported players,
/// [`Players::OpponentsWho`] or the player a resolving effect targets ("creatures that player
/// controls can't attack this turn") give the player rule [`RuleKind::PlayerCantAttack`].
pub(super) fn of_creatures_cant_attack(
    players: Players,
    supported_players: bool,
) -> Result<RuleKind, Unchecked> {
    if matches!(players, Players::You) {
        Ok(RuleKind::CreaturesCantAttack)
    } else if supported_players || matches!(players, Players::OpponentsWho(_) | Players::Target(_))
    {
        Ok(RuleKind::PlayerCantAttack)
    } else {
        Err(Unchecked::Players)
    }
}

/// "Creatures can't attack you", for the controller of the permanent that says it. "Creatures they
/// control can't attack you this turn" is for the player whom a resolving effect names.
pub(super) fn of_creatures_cant_attack_you(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    let named = matches!(
        (rule.what, rule.players),
        (
            Governed::AttackYou(_)
                | Governed::AttackYouOrYourPlaneswalkers(_)
                | Governed::AttackYouOrYourPermanents(_),
            Players::ThatPlayer
        ) | (
            // "If a player does, creatures that player controls can't attack you", of each player
            // who controls one of the permanents the instruction before acted on.
            Governed::AttackYouOrYourPlaneswalkers(_),
            Players::ControllerOf(Objects::Those)
        )
    );
    if named {
        Ok(RuleKind::CantAttackYou)
    } else {
        for_controller(rule, RuleKind::CantAttackYou)
    }
}

/// [`RuleKind::of`] for a combat requirement, restriction or cost to attack: the shapes the
/// combat declarations find, each made with [`When::AsUsual`].
#[allow(
    clippy::too_many_lines,
    reason = "every combat rule change is classified explicitly"
)]
pub(super) fn of_combat(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    if rule.when != When::AsUsual {
        return Err(Unchecked::Rule);
    }
    match rule.what {
        // The combat requirements and restrictions are asked of the creature they are about,
        // so each is for "you" or for nobody, as "This creature can't block." is.
        // Or of the creature an effect names as it resolves ("all creatures able to block target
        // creature this turn do so"): the card table refuses a static ability about it, as for
        // `MustBeBlocked`.
        Governed::MustBlock(Objects::This | Objects::AttachedTo | Objects::Target(_)) => {
            for_controller(rule, RuleKind::MustBlock)
        }
        // Of the creature with the ability, or of the creature an effect names as it
        // resolves: the card table refuses a static ability about another ([`super::registration::named_by`]).
        Governed::MustBeBlocked(_) => for_controller(rule, RuleKind::MustBeBlocked),
        Governed::RequireBlock { blockers, .. } => {
            let Objects::All {
                zone: Zone::Battlefield,
                filter,
            } = blockers
            else {
                return Err(Unchecked::Rule);
            };
            if !of_a_permanent(*filter)
                || filter.needs_a_resolution()
                || filter.reads_source_power()
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::RequireBlock)
        }
        // Of the attacker with the ability, or of the one that the permanent with it is attached to.
        // The filter is read of each creature as blockers are declared.
        Governed::MustBlockBy {
            attackers: Objects::This | Objects::AttachedTo,
            blockers,
        } => {
            if !of_a_permanent(*blockers)
                || blockers.needs_a_resolution()
                || blockers.reads_source_power()
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::MustBlockBy)
        }
        // Of a group too: "Blue creatures you control can't be blocked.", whose filter is read as
        // blockers are declared.
        what @ Governed::BeBlocked(_) => {
            if (what.group()).is_some_and(|group| !of_a_permanent(group.filter)) {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BeBlocked)
        }
        // A target paired with the source is remembered at resolution. Other filters are read
        // as blockers are declared, without the resolution's targets or the source's power.
        Governed::BlockedBy {
            attackers: Objects::This,
            by,
        } if by.targeted_blocker().is_some() => for_controller(rule, RuleKind::BlockedBy),
        // Compared with the permanent that says it, so it is about a group of attackers: said of
        // one creature by itself it is `BlockedBy::LesserPower`.
        Governed::BlockedBy {
            attackers: Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those,
            by: BlockedBy::SourceLesserPower,
        }
        // A requirement of each attacker, which the declaration of blockers counts for the
        // creatures a rule names, not for those a filter accepts.
        | Governed::BlockedBy {
            attackers: Objects::All { .. } | Objects::Other(_),
            by: BlockedBy::ExactlyOneIfAble,
        } => Err(Unchecked::Rule),
        // Only an effect on one creature remembers the player chosen.
        Governed::BlockedBy {
            attackers: Objects::All { .. } | Objects::Other(_),
            by,
        } if by.names_a_chosen_player() => Err(Unchecked::Rule),
        Governed::BlockedBy { by, .. } => {
            if by
                .filter()
                .is_some_and(|f| f.needs_a_resolution() || f.reads_source_power())
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BlockedBy)
        }
        Governed::BlocksOnly {
            blockers,
            attackers,
        } => {
            // The blocker's own power is there to compare as blockers are declared. That of
            // another source is not.
            let own_power =
                blockers == Objects::This && *attackers == vellum_card::Filter::NO_STRONGER_THAN_THIS;
            // So is the toughness of the creature that the permanent with the ability is attached to.
            if blockers == Objects::AttachedTo
                && *attackers == vellum_card::Filter::WEAKER_THAN_BLOCKERS_TOUGHNESS
            {
                return for_controller(rule, RuleKind::BlocksOnly);
            }
            if attackers.needs_a_resolution()
                || (attackers.reads_source_power() && !own_power)
                || matches!(
                    blockers,
                    Objects::All { filter, .. }
                        if filter.needs_a_resolution() || filter.reads_source_power()
                )
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BlocksOnly)
        }
        // Of the creature with the ability, of the one that the permanent with it is attached to,
        // or of the creatures a filter accepts.
        Governed::ReachAgainst(
            Objects::This
            | Objects::AttachedTo
            | Objects::All {
                zone: Zone::Battlefield,
                ..
            },
            attackers,
        ) => {
            let unread = |filter: &vellum_card::Filter| {
                filter.needs_a_resolution() || filter.reads_source_power()
            };
            if unread(attackers)
                || matches!(rule.what.about(), Some(Objects::All { filter, .. }) if unread(&filter))
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::ReachAgainst)
        }
        what @ (Governed::BlocksShadow(objects)
        | Governed::BlockThoughTapped(objects)
        | Governed::BlockDespiteLandwalk(objects))
            if matches!(
                objects,
                Objects::This
                    | Objects::AttachedTo
                    | Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    }
            ) =>
        {
            if let Objects::All { filter, .. } = objects
                && (filter.needs_a_resolution() || filter.reads_source_power())
            {
                return Err(Unchecked::Filter);
            }
            let kind = if let Governed::BlocksShadow(_) = what {
                RuleKind::BlocksShadow
            } else if let Governed::BlockThoughTapped(_) = what {
                RuleKind::BlockThoughTapped
            } else {
                RuleKind::BlocksDespiteLandwalk
            };
            for_controller(rule, kind)
        }
        Governed::AttackDespiteDefender(objects) => {
            if let Objects::All { filter, .. } = objects
                && (filter.needs_a_resolution() || filter.reads_source_power())
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::IgnoresDefender)
        }
        Governed::AttackDespiteDefenderAgainst(players) => {
            if players != Players::DefendingPlayer && players.needs_a_resolution() {
                return Err(Unchecked::Players);
            }
            for_controller(rule, RuleKind::IgnoresDefenderAgainst)
        }
        // Of the creature with the ability, of the one that is enchanted or equipped by the
        // permanent with it ("Enchanted creature attacks each combat if able."), or of the
        // creatures an effect names as it resolves ("target creature attacks this turn if able",
        // "that token attacks this combat if able"): the card table refuses a static ability
        // about another, as for `MustBeBlocked`.
        Governed::MustAttack(
            Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those,
        ) => for_controller(rule, RuleKind::MustAttack),
        // "Goblin creatures attack each combat if able.": the filter is read as attackers are
        // declared.
        // "Creatures of the creature type of your choice attack this turn if able": the type is
        // kept with the rule as the effect begins.
        what @ Governed::MustAttack(_) if let Some(group) = what.group() => {
            if !of_a_permanent_or_the_chosen_type(group.filter) {
                return Err(Unchecked::Filter);
            }
            // "Creatures target opponent controls attack this turn if able": the filter's "you" is
            // the player the effect began for, whom a static ability can't name
            // ([`super::number`]).
            if matches!(rule.players, Players::Target(_)) {
                return Ok(RuleKind::MustAttack);
            }
            for_controller(rule, RuleKind::MustAttack)
        }
        // Of the same creatures as `MustAttack`: "target creature blocks this turn if able",
        // "Enchanted creature ... blocks each combat if able."
        Governed::BlocksAnyIfAble(
            Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those,
        ) => for_controller(rule, RuleKind::BlocksAnyIfAble),
        // "Creatures your opponents control block this turn if able": the filter is read as blockers
        // are declared.
        what @ Governed::BlocksAnyIfAble(_) if let Some(group) = what.group() => {
            if !of_a_permanent(group.filter) {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BlocksAnyIfAble)
        }
        // "You choose how those creatures block" and "You choose which creatures attack this turn":
        // for the players whose creatures they are.
        what @ (Governed::ChooseBlocks(Players::You) | Governed::ChooseAttackers(Players::You)) => {
            if matches!(
                rule.players,
                Players::You | Players::EachOpponent | Players::EachPlayer
            ) {
                Ok(if let Governed::ChooseBlocks(_) = what {
                    RuleKind::ChooseBlocks
                } else {
                    RuleKind::ChooseAttackers
                })
            } else {
                Err(Unchecked::Players)
            }
        }
        // A requirement to attack some players, which the requirements to attack count with the
        // others. Of the creatures an effect names as it resolves, never of a static ability's
        // ([`super::number`]), and of players read for the creature's owner. "You" is the player who
        // controls the effect ("Target creature an opponent controls attacks you this turn if
        // able."), whom the effect keeps as it keeps "that player" and a chosen one.
        Governed::AttacksPlayerIfAble(_)
            if matches!(
                rule.players,
                Players::You
                    | Players::EachOpponent
                    | Players::EachPlayer
                    | Players::ThatPlayer
                    | Players::Chosen
            ) =>
        {
            Ok(RuleKind::MustAttack)
        }
        // "All creatures attack enchanted creature's controller each combat if able.": of the
        // creatures a filter accepts as attackers are declared, and of the player who controls
        // what the permanent with the ability is attached to then.
        Governed::AttacksPlayerIfAble(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) if matches!(rule.players, Players::ControllerOf(Objects::AttachedTo)) => {
            if of_a_permanent(filter) {
                Ok(RuleKind::AttacksHostsController)
            } else {
                Err(Unchecked::Filter)
            }
        }
        Governed::AttacksPlayerIfAble(_) => Err(Unchecked::Players),
        // Of a creature an effect names as it resolves and the permanent it must attack, never of a
        // static ability's ([`super::number`]).
        Governed::AttacksPermanentIfAble(
            Objects::Target(_) | Objects::Those,
            Objects::This | Objects::Target(_),
        ) => for_controller(rule, RuleKind::AttacksPermanent),
        // Of the creatures of the players an effect names as it resolves, never of a static
        // ability's ([`super::number`]).
        // The permanent is the source, or the player to attack is the one who controls the effect
        // or the other of the two it names.
        Governed::PlayersCreaturesAttackPermanentIfAble(Objects::This)
        | Governed::PlayersCreaturesAttackYouIfAble
        | Governed::AttackEachOther
            if matches!(rule.players, Players::Target(_)) =>
        {
            Ok(RuleKind::AttacksPermanent)
        }
        // Of the creatures on the battlefield as attackers are declared, so the filter reads
        // nothing of the resolution that started it.
        Governed::AttacksOthersIfAble(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) => {
            if !of_a_permanent(filter) {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::AttacksOthers)
        }
        // Of the declaration of each opponent as a whole, read of the permanents that say it.
        what @ (Governed::MustAttackYouOrPlaneswalkers | Governed::AllAttackIfAnyDoes) => {
            if matches!(rule.players, Players::EachOpponent) {
                Ok(if let Governed::AllAttackIfAnyDoes = what {
                    RuleKind::AllAttackIfAnyDoes
                } else {
                    RuleKind::MustAttackYouOrPlaneswalkers
                })
            } else {
                Err(Unchecked::Players)
            }
        }
        // Of the creature with the ability, or of the one that the permanent with it is attached to.
        Governed::AttacksIfOthersAttack(Objects::This | Objects::AttachedTo) => {
            for_controller(rule, RuleKind::AttacksIfOthersAttack)
        }
        // Of the creature an effect goads, never of a static ability's ([`super::registration::named_by`]).
        Governed::Goaded => for_controller(rule, RuleKind::Goaded),
        // Of the creatures a filter accepts as attackers are declared, or of those that a static
        // ability is about or an effect names. A filter that asks which creatures are goaded would
        // read itself.
        what @ Governed::GoadedMatching(objects) => match what.group() {
            Some(group) if !of_a_permanent(group.filter) || asks_who_is_goaded(&group.filter) => {
                Err(Unchecked::Filter)
            }
            None if !goads_these(objects) => Err(Unchecked::Rule),
            _ => for_controller(rule, RuleKind::Goaded),
        },
        // Of the creature with the ability, or of the one that the permanent with it is attached to
        // ("Enchanted creature ... can't attack alone."), whoever controls that creature.
        Governed::Alone {
            attack,
            block,
            creatures: Objects::This | Objects::AttachedTo,
        }
        | Governed::UnlessGreaterPower {
            attack,
            block,
            creatures: Objects::This | Objects::AttachedTo,
        } if attack || block => for_controller(rule, RuleKind::Alone),
        Governed::UnlessOthers {
            attack,
            block,
            creatures: Objects::This | Objects::AttachedTo,
            others: 1..,
        } if attack || block => for_controller(rule, RuleKind::Alone),
        Governed::UnlessAlso { with, .. } => super::company::of_unless_also(rule, with),
        Governed::OnlyTheseAttack(_) | Governed::OnlyTheseBlock(_) => {
            super::company::of_piles(rule)
        }
        // Of the same creatures, or of the creature an effect names as it resolves.
        Governed::OnlyAttacksAlone(Objects::This | Objects::AttachedTo | Objects::Target(_)) => {
            for_controller(rule, RuleKind::Alone)
        }
        Governed::CombatLimit {
            attackers,
            blockers,
        } if (attackers.is_some() || blockers.is_some())
            && matches!(rule.players, Players::EachPlayer) =>
        {
            Ok(RuleKind::CombatLimit)
        }
        // "Each opponent can't block with more than one creature this combat.": each of them blocks
        // apart from the others, and has the limit alone (see CR 802.4).
        Governed::CombatLimit {
            attackers: None,
            blockers: Some(_),
        } if matches!(rule.players, Players::EachOpponent) => Ok(RuleKind::CombatLimit),
        // Of the attackers of any player, against the controller of the permanent that says it.
        Governed::AttackLimitAgainst(Players::You, _)
            if matches!(rule.players, Players::EachPlayer) =>
        {
            Ok(RuleKind::PlayerAttackersLimited)
        }
        Governed::AttackCost(_)
        | Governed::AttackCostWithPlaneswalkers(_)
        | Governed::AttackCostWithPlaneswalkersBy(_)
        | Governed::AttackTaxPerCounter
        | Governed::WalkerAttackTax(_) => for_controller(rule, RuleKind::AttackCost),
        // The planeswalkers are found by their controller, whom creatures attack beside them.
        Governed::AttackLifeCost { defended, .. } => {
            if defended == YOUR_PLANESWALKERS {
                for_controller(rule, RuleKind::AttackCost)
            } else {
                Err(Unchecked::Filter)
            }
        }
        // Of the creatures of the players it is for, as each player's attackers are declared.
        Governed::AttackNearest(_) => {
            if matches!(
                rule.players,
                Players::You | Players::EachOpponent | Players::EachPlayer
            ) {
                Ok(RuleKind::CantAttackYou)
            } else {
                Err(Unchecked::Players)
            }
        }
        // Of the creature with the ability, and of the opponents of its controller who have the
        // most life as attackers are declared.
        Governed::AttackHighestLifeOpponent => {
            for_controller(rule, RuleKind::AttacksHostsController)
        }
        // Of the creature with the ability, whose controller pays with permanents a filter accepts
        // as attackers are declared.
        Governed::AttackCostAnywhereBy(_) if matches!(rule.players, Players::EachPlayer) => {
            Ok(RuleKind::AttackCost)
        }
        Governed::AttackCostPart {
            creatures: Objects::This,
            cost,
        }
        | Governed::AttackOrBlockCostPart(cost) => match cost.paid_to_attack() {
            Some((_, chosen))
                if !chosen.filter.needs_a_resolution() && !chosen.filter.reads_source_power() =>
            {
                for_controller(rule, RuleKind::AttackCostPart)
            }
            Some(_) => Err(Unchecked::Filter),
            None => Err(Unchecked::Rule),
        },
        Governed::BlockCost(cost)
            if matches!(rule.players, Players::EachPlayer)
                && cost.x == 0
                && cost.hybrid.is_empty() =>
        {
            Ok(RuleKind::BlockCost)
        }
        // Of the creature with the ability, of the one that the permanent with it is attached to, or
        // of the creatures a filter accepts, whose controller pays.
        Governed::BlockCostAgainst {
            blockers:
                blockers @ (Objects::This
                | Objects::AttachedTo
                | Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }),
            attackers,
            cost,
        } => {
            let unread = |filter: &vellum_card::Filter| {
                filter.needs_a_resolution() || filter.reads_source_power()
            };
            if unread(attackers)
                || matches!(blockers, Objects::All { filter, .. } if unread(&filter))
            {
                return Err(Unchecked::Filter);
            }
            let resolves = matches!(cost, vellum_card::CostPart::GenericFor(amount)
                if amount.needs_a_resolution());
            if !cost.paid_to_block() || resolves {
                return Err(Unchecked::Rule);
            }
            for_controller(rule, RuleKind::BlockCostAgainst)
        }
        // Said by a resolved effect alone, which keeps the amount it began with ([`super::number`]).
        Governed::BlockCostBy(_) if matches!(rule.players, Players::EachPlayer) => {
            Ok(RuleKind::BlockCost)
        }
        // Per-creature combat cost on the creature with the ability, or on an enchanted or equipped
        // creature, read at declaration.
        Governed::CombatCostOn(Objects::This | Objects::AttachedTo, cost)
        | Governed::AttackCostOn(Objects::This | Objects::AttachedTo, cost)
            if cost.x == 0 && cost.hybrid.is_empty() =>
        {
            for_controller(rule, RuleKind::CombatCostOn)
        }
        Governed::CombatCostOnBy(Objects::This | Objects::AttachedTo, amount)
            if !amount.needs_a_resolution() =>
        {
            for_controller(rule, RuleKind::CombatCostOn)
        }
        // A set of attackers is read as blockers are declared, and only every attacker is.
        what @ Governed::BlocksIfAble {
            attackers: Objects::All { .. },
            ..
        } if !what.blocks_every_attacker() => Err(Unchecked::Filter),
        Governed::BlocksByRandomPiles if rule.players == Players::EachPlayer => {
            Ok(RuleKind::BlocksByRandomPiles)
        }
        // Of a blocker and an attacker an effect names as it resolves, never of a static
        // ability's ([`super::number`]).
        Governed::BlocksIfAble { .. } => for_controller(rule, RuleKind::BlocksIfAble),
        // Of the creature with the ability or the one an effect names as it resolves, or of
        // the creatures a filter accepts ([`super::number`]).
        Governed::AssignsCombatDamage {
            creatures: Objects::All { filter, .. },
            ..
        } if filter.needs_a_resolution() || filter.reads_source_power() => Err(Unchecked::Filter),
        Governed::AssignsCombatDamage { .. } => for_controller(rule, RuleKind::AssignsCombatDamage),
        // About other creatures than a check finds it on, a restriction on nothing, or a
        // limit or a cost to block for some players only.
        Governed::MustBlock(_)
        | Governed::MustAttack(_)
        | Governed::BlocksAnyIfAble(_)
        | Governed::BlocksByRandomPiles
        | Governed::AttacksOthersIfAble(_)
        | Governed::AttacksPermanentIfAble(..)
        | Governed::PlayersCreaturesAttackPermanentIfAble(_)
        | Governed::PlayersCreaturesAttackYouIfAble
        | Governed::AttackEachOther
        | Governed::AttacksIfOthersAttack(_)
        | Governed::MustBlockBy { .. }
        | Governed::Alone { .. }
        | Governed::UnlessGreaterPower { .. }
        | Governed::UnlessOthers { .. }
        | Governed::OnlyAttacksAlone(_)
        | Governed::CombatLimit { .. }
        | Governed::AttackLimitAgainst(..)
        | Governed::BlockCost(_)
        | Governed::AttackCostAnywhereBy(_)
        | Governed::BlockCostBy(_)
        | Governed::AttackCostPart { .. }
        | Governed::BlockCostAgainst { .. }
        | Governed::CombatCostOn(_, _)
        | Governed::AttackCostOn(_, _)
        | Governed::CombatCostOnBy(..)
        | Governed::ReachAgainst(..)
        | Governed::BlocksShadow(_)
        | Governed::BlockThoughTapped(_)
        | Governed::PayManaValueInstead(_)
        | Governed::BlockDespiteLandwalk(_)
        | Governed::ChooseBlocks(_)
        | Governed::ChooseAttackers(_)
        | Governed::CastSpells(_)
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::EnterFromZone { .. }
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
        | Governed::TakeStep(_)
        | Governed::TakePhase(_)
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::Block(_)
        | Governed::UntapInUntapStep(_)
        | Governed::BlockAnyNumber(_)
        | Governed::BlockAdditional(..)
        | Governed::BlockAdditionalAmount(..)
        | Governed::Attack(_)
        | Governed::AttackOrBlock(_)
        | Governed::AttackYouOrYourPlaneswalkers(_)
        | Governed::AttackYouOrYourPermanents(_)
        | Governed::AttackPlayersOrPlaneswalkers(..)
        | Governed::AttackYou(_)
        | Governed::AttackItsOwner(_)
        | Governed::AttackItsOwnerOrPlaneswalkers(_)
        | Governed::CannotRepeatDefender
        | Governed::ActivateAbilities { .. }
        | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
        | Governed::ActivateTapAbilities(_)
        | Governed::ActivateAbilitiesOf(_)
        | Governed::Counter(_)
        | Governed::CounterBy { .. }
        | Governed::CounterAny
        | Governed::DrawDuringDrawStepOf(_)
        | Governed::TargetGraveyardCards
        | Governed::TargetWithSpellsOrActivated
        | Governed::TapOthersLandsForMana
        | Governed::CantSearchLibraryByOpponents
        | Governed::SearchLibraries
        | Governed::ControlSearchAndExileFound
        | Governed::BlockSameSector
        | Governed::CycleCards
        | Governed::MayVoteAgain
        | Governed::ChooseVotes
        | Governed::EchoCostZero
        | Governed::LandDuringCascade
        | Governed::Ignored
        | Governed::EndedFor(_)
        | Governed::CantCauseDiscardOrSacrifice
        | Governed::CantCauseSacrifice
        | Governed::ProtectTokensFromOwnTriggers
        | Governed::CantBeTargetedByOpponents(_)
        | Governed::CantBeTargetedByOpponentsSpells { .. }
        | Governed::CantBeTargetedByOpponentsAbilities { .. }
        | Governed::CantBeTargetedBySpells { .. }
        | Governed::TargetedBySource(..)
        | Governed::CantTargetWithAbilities(_)
        | Governed::IgnoreOpponentHexproof
        | Governed::IgnoreOpponentHexproofFor(_)
        | Governed::PreventDamage { .. }
        | Governed::PreventDamageBy { .. }
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AbilityCostsBy { .. }
        | Governed::AbilityCostPart { .. }
        | Governed::UnlockCosts(_)
        | Governed::MorphCost(_)
        | Governed::AlternativeCost { .. }
        | Governed::GrantWarp { .. }
        | Governed::GrantEvoke { .. }
        | Governed::CastFreeOnceEachTurn { .. }
        | Governed::LifeForManaValueOnce { .. }
        | Governed::CollectEvidenceInstead { .. }
        | Governed::KeyedCost { .. }
        | Governed::GrantPayment { .. }
        | Governed::GrantCastAbility { .. }
        | Governed::GrantFirstCastAbility { .. }
        | Governed::GrantFirstCastKeyword { .. }
        | Governed::LifeForMana(_)
        | Governed::PayLifeForMana { .. }
        | Governed::LifeForLess { .. }
        | Governed::PayLifeToCastOrActivate
        | Governed::ForbidManaLifeAndNonlandSacrifice
        | Governed::ForbidLifeAndCreatureSacrifice
        | Governed::ManaAbilitiesCostLife { .. }
        | Governed::GrantEmerge { .. }
        | Governed::GrantMadness(_)
        | Governed::GrantRebound(_)
        | Governed::GrantSplitSecond(_)
        | Governed::GrantConspire(_)
        | Governed::GrantConspireFrom { .. }
        | Governed::GrantCasualty { .. }
        | Governed::GrantOffspring { .. }
        | Governed::PayMoreForCounters { .. }
        | Governed::GrantReplicate(_)
        | Governed::GrantReplicateCost { .. }
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
        | Governed::ExtraLoyaltyActivations(_)
        | Governed::ExtraPowerUpActivations(_)
        | Governed::ExtraDevotion(_)
        | Governed::MaximumHandSize(_)
        | Governed::ExtraLandPlays(_)
        | Governed::PlayLandsNamed(_)
        | Governed::PlayLands
        | Governed::PayLifeFromLibrary
        | Governed::PlayLandsFrom(_)
        | Governed::PlayMatchingLandsFrom { .. }
        | Governed::UntapDuringUntapStepOf { .. }
        | Governed::TriggersAgain { .. }
        | Governed::EnteringCausesNoTriggers(_)
        | Governed::DyingCausesNoTriggers(_)
        | Governed::EnteringCausesNoTriggersOf { .. }
        | Governed::OfPermanents { .. }
        | Governed::GetCounters(_)
        | Governed::GetAnyCounters
        | Governed::RemoveCounters { .. }
        | Governed::VentureCap(_)
        | Governed::MoreSpellsThisTurn(_)
        | Governed::CastExiledWithThis { .. }
        | Governed::CastOwnedExiledWithThis { .. }
        | Governed::PlayExiledFreeOnceOnYourTurn
        | Governed::PlayLinkedOneSpellPerTurn
        | Governed::PlayExiledWithThis
        | Governed::LinkedCast(_)
        | Governed::PlayExiledWithThisForLess(_)
        | Governed::PlayOneExiledWithThis
        | Governed::CastOncePerType(_)
        | Governed::PlayOwnExiledWithThis
        | Governed::OneForeignCastFromLinkedExile
        | Governed::LinkedPlayOnOwnTurn
        | Governed::PlayOwnExiledThisTurn
        | Governed::LookAtExiledWithThis
        | Governed::CastFromLibraryTop { .. }
        | Governed::CastFromLibraryTopOnceEachTurn { .. }
        | Governed::CastFromLibraryTopWithParts { .. }
        | Governed::CastFromLibraryTopWithHaste(_)
        | Governed::CastTopWithCounter { .. }
        | Governed::GraveyardKeyed { .. }
        | Governed::PlotFromLibraryTop
        | Governed::PlayOtherGraveyardsAsYours
        | Governed::PlayFromHandOf { .. }
        | Governed::PlayOpponentLibraryTop { .. }
        | Governed::CastFromGraveyard { .. }
        | Governed::CastOnceFromGraveyard { .. }
        | Governed::CastFromOwnGraveyardExiling(_)
        | Governed::CastTopOfOwnGraveyardExiling(_)
        | Governed::CastFromGraveyardForLife(_)
        | Governed::CastFromAnyGraveyard { .. }
        | Governed::SpendAsAnyColor(_)
        | Governed::SpendAnyTypeToCast(_)
        | Governed::SpendAnyTypeToActivate(_)
        | Governed::SpendColorAsAnyColor(..)
        | Governed::Equip(_)
        | Governed::SpendAsAnyColorToCast(_)
        | Governed::SpendAsAnyColorForAnything
        | Governed::SpendOnlyAs { .. }
        | Governed::PlayFromExile { .. }
        | Governed::CastFromExile { .. }
        | Governed::PlayFromExileOnceEachTurn { .. }
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::BeSacrificed(_)
        | Governed::Regenerate(_)
        | Governed::CantPhaseIn(_)
        | Governed::CantUntap(_)
        | Governed::BecomeSuspected(_)
        | Governed::Crew(_)
        | Governed::Transform(_)
        | Governed::SpellXAtMost(_)
        | Governed::CountedAsNamedBySpell { .. }
        | Governed::CantTargetWhenCasting(_)
        | Governed::UmbraArmor(_)
        | Governed::UntapAtMost { .. }
        | Governed::UntapOnlyChosenType(_)
        | Governed::TurnFaceUp(_)
        | Governed::IgnoreHexproof(_)
        | Governed::TriggerWard(_)
        | Governed::BeAttackedWithPlaneswalkers
        | Governed::CantAttackMatchingPlaneswalkers { .. }
        | Governed::PlayerBeAttacked
        | Governed::AttackPlayer(_)
        | Governed::BeAttacked(_)
        | Governed::StationsWith { .. }
        | Governed::StationsWithPowerTimes { .. }
        | Governed::CrewsWith { .. } => Err(Unchecked::Rule),
    }
}

/// "Planeswalkers you control", the only planeswalkers that a cost to attack in life names.
const YOUR_PLANESWALKERS: Objects = Objects::All {
    zone: vellum_card::Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(vellum_card::Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]),
};

/// `kind`, a change asked of the permanent it is about, if it is for "you", the permanent's
/// controller.
pub(super) fn for_controller(rule: &RuleChange, kind: RuleKind) -> Result<RuleKind, Unchecked> {
    if matches!(rule.players, Players::You) {
        Ok(kind)
    } else {
        Err(Unchecked::Players)
    }
}

/// The kind of "can block an additional creature each combat", said of the creature with the
/// ability, of the one it is attached to, of one an effect targets, or of the creatures a filter
/// accepts. The filter is read of each blocker, for the controller of the permanent that says it.
/// One with a counted number is never of a target: a resolved effect would have to keep the number.
pub(super) fn of_more_blocks(what: Governed) -> Result<RuleKind, Unchecked> {
    let (blockers, counted) = if let Governed::BlockAdditional(blockers, 1..) = what {
        (blockers, false)
    } else if let Governed::BlockAdditionalAmount(blockers, amount) = what
        && !amount.needs_a_resolution()
    {
        // Read anew at each declaration, for the permanent that says it.
        (blockers, true)
    } else {
        return Err(Unchecked::Rule);
    };
    if let Some(group) = what.group() {
        if !of_a_permanent(group.filter) {
            return Err(Unchecked::Filter);
        }
    } else if !(matches!(blockers, Objects::This | Objects::AttachedTo)
        || matches!(blockers, Objects::Target(_)) && !counted)
    {
        return Err(Unchecked::Rule);
    }
    Ok(RuleKind::BlockAdditional)
}

/// Whether `objects` are creatures that [`Governed::GoadedMatching`] may be about besides a group:
/// the permanent with the ability, the one it is attached to, or what an effect names as it
/// resolves.
fn goads_these(objects: Objects) -> bool {
    if let Objects::And(one, other) = objects {
        goads_these(*one) && goads_these(*other)
    } else {
        matches!(
            objects,
            Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those
        )
    }
}

/// Whether `filter` asks which creatures are goaded.
fn asks_who_is_goaded(filter: &Filter) -> bool {
    let mut asks = false;
    filter.walk(&mut |node| asks |= matches!(node, Node::Filter(Filter::Goaded)));
    asks
}
