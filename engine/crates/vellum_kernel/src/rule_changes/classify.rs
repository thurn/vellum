//! Which [`RuleKind`] each rule change a card says is ([`RuleKind::of`]).
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{
    AbilitySources, AddedGrant, Assigns, CostPart, EquipRule, Filter, Governed, Group, Named,
    Objects, Players, RuleChange, SpellCost, TriggerSources, TurnStep, When, Zone,
};

use super::{
    RuleKind, Unchecked, of_a_permanent, of_a_permanent_or_an_amount,
    of_a_permanent_or_the_chosen_type, of_a_spells_characteristics, of_ability_cost,
    of_cast_zone_and_characteristics, of_casting, of_combat, of_cost, of_library_casts,
    of_library_casts_or_the_chosen_type, of_more_blocks, of_permanents, of_targeting, paid_beside,
};

impl RuleKind {
    /// The kind of change `rule` is, or the part of it no code reads.
    #[allow(
        clippy::too_many_lines,
        reason = "every pair of change and time is classified explicitly"
    )]
    pub fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
        let for_controller = |kind| {
            matches!(rule.players, Players::You)
                .then_some(kind)
                .ok_or(Unchecked::Players)
        };
        let supported_players = matches!(
            rule.players,
            Players::You | Players::EachOpponent | Players::EachPlayer
        );
        let for_players = |kind| supported_players.then_some(kind).ok_or(Unchecked::Players);
        match (rule.what, rule.when) {
            (Governed::CastFromZone { zones, spells }, When::Never) if !zones.is_empty() => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::CantCastFromZone)
            }
            // To play a card is to play it as a land or cast it as a spell (see CR 701.18b). Casts
            // are stopped as those of `CastFromZone` are, and land plays ask for this by itself.
            (Governed::PlayFromZone { zones }, When::Never) if !zones.is_empty() => {
                for_players(RuleKind::CantCastFromZone)
            }
            (Governed::EnterFromZone { from, .. }, When::Never) if !from.is_empty() => {
                for_players(RuleKind::CantEnterFromZone)
            }
            (Governed::SpellCap { spells, limit }, When::Never) => {
                super::spell_cap::of_spell_cap(rule.players, spells, limit)
            }
            // A resolving effect may say it of the player it targets, "Target player can't cast
            // spells this turn", of the one an event named, or of its target's owner. A static ability may say it of
            // "each opponent who attacked you ... this turn", or of the player its creature attacks.
            (Governed::CastSpells(filter), when) => {
                let named = matches!(rule.players, Players::Target(_) | Players::ThatPlayer)
                    || matches!(when, When::Never)
                        && matches!(rule.players, Players::OwnerOf(Objects::Target(_)));
                let attackers = matches!(when, When::Never)
                    && matches!(
                        rule.players,
                        Players::OpponentsWhoAttackedYou | Players::DefendingPlayer
                    );
                of_casting(filter, when, supported_players || named || attackers)
            }
            // Each permanent remembers its own use, so once each turn is for "you".
            (
                Governed::AlternativeCost {
                    once_each_turn: true,
                    ..
                }
                | Governed::CastFreeOnceEachTurn { .. },
                _,
            ) if !matches!(rule.players, Players::You) => Err(Unchecked::Players),
            // A resolving effect may say it of the player an event named: "spells they cast this
            // turn cost {2} more to cast". A static ability of an Aura may say it of the player it
            // enchants now: "Spells enchanted player casts cost {2} more to cast" (`number_for`).
            (Governed::SpellCosts { spells, .. }, When::AsUsual)
                if matches!(rule.players, Players::ThatPlayer | Players::Enchanted) =>
            {
                of_cost(rule.what, spells)
            }
            (
                Governed::SpellCosts { spells, .. } | Governed::AlternativeCost { spells, .. },
                When::AsUsual,
            )
            | (Governed::AlternativeCost { spells, .. }, When::AsInstant) => {
                of_cost(rule.what, spells).and_then(for_players)
            }
            (
                Governed::KeyedCost { spells, .. }
                | Governed::GrantWarp { cards: spells, .. }
                | Governed::CastFreeOnceEachTurn { spells, .. }
                | Governed::CollectEvidenceInstead { spells, .. },
                When::AsUsual,
            ) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::KeyedCost)
            }
            // "Noncreature spells you cast from exile have convoke": the zone is read of the spell
            // as its cost is paid, as a cost change's is.
            (Governed::GrantPayment { spells, .. }, When::AsUsual) => {
                if !of_a_spells_characteristics(spells) && !of_cast_zone_and_characteristics(spells)
                {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::GrantPayment)
            }
            (Governed::LifeForMana(_), When::AsUsual) => for_players(RuleKind::LifeForMana),
            // Each permanent that says it offers it once, so it is asked of the permanents.
            (Governed::LifeForLess { spells, .. }, When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::LifeForLess)
            }
            (Governed::ForbidManaLifeAndNonlandSacrifice, When::Never) => {
                for_players(RuleKind::ForbidManaLifeAndNonlandSacrifice)
            }
            (Governed::PayLifeToCastOrActivate, When::Never) => {
                for_players(RuleKind::CantPayLifeToCast)
            }
            (
                Governed::ManaAbilitiesCostLife {
                    of: Objects::This, ..
                },
                When::AsUsual,
            ) => for_controller(RuleKind::ManaAbilitiesCostLife),
            (Governed::GrantEmerge { spells }, When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::GrantEmerge)
            }
            (Governed::GrantMadness(cards), When::AsUsual) => {
                if !of_a_spells_characteristics(cards) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::GrantMadness)
            }
            // Only its controller activates a permanent's abilities (see CR 606.3), so the
            // change is asked of the permanent, and is for "you" or for nobody.
            (Governed::ActivateLoyaltyAbilities(Objects::This), When::AsInstant) => {
                for_controller(RuleKind::LoyaltyAsInstant)
            }
            (what, When::Never) if super::bans_loyalty(what) => {
                for_players(RuleKind::CantActivateLoyalty)
            }
            // Its controller declares the block (see CR 509.1a), so the change is asked of the
            // creature, or of the Aura or Equipment attached to it ("Enchanted creature can't
            // block."), or of the creature an effect names as it resolves ("Target creature
            // can't block this turn."), and is for "you" or for nobody.
            (
                Governed::Block(
                    Objects::This
                    | Objects::AttachedTo
                    | Objects::Target(_)
                    | Objects::Those
                    | Objects::ExceptThose(Objects::Target(_)),
                ),
                When::Never,
            ) => for_controller(RuleKind::CantBlock),
            // "Creatures without flying can't block this turn": the filter is read, for the player
            // whose spell or ability said it or for the controller of the permanent that says it,
            // of each creature as blockers are declared. An amount in it is one that a resolved effect
            // counted as it began, which only such an effect may say (the definition check).
            (what @ Governed::Block(_), When::Never)
                if let Some(Group { filter, .. }) = what.group() =>
            {
                if !of_a_permanent_or_an_amount(filter) && !super::filters::of_a_permanent_beside_a_target(filter) {
                    return Err(Unchecked::Filter);
                }
                // "Other creatures that player controls": read for the target's controller.
                if let Players::ControllerOf(Objects::Target(_)) = rule.players {
                    return Ok(RuleKind::CantBlock);
                }
                for_controller(RuleKind::CantBlock)
            }
            // "This creature doesn't untap during your untap step" as a static ability, and
            // "That creature doesn't untap during its controller's untap step for as long as
            // ..." as a resolved effect on each permanent it names.
            // "Islands don't untap during their controllers' untap steps" is read of each
            // permanent as the step begins, with the type the permanent that says it chose.
            (what @ Governed::UntapInUntapStep(_), When::Never) => {
                if (what.group())
                    .is_some_and(|group| !of_a_permanent_or_the_chosen_type(group.filter))
                {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::StaysTapped)
            }
            // "You may choose not to untap this artifact during your untap step": the active
            // player chooses for the permanents they control (see CR 502.3), so the change is
            // asked of the permanent itself, and is for "you" or for nobody.
            (Governed::UntapInUntapStep(Objects::This), When::Optionally) => {
                for_controller(RuleKind::MayStayTapped)
            }
            // "Damage isn't removed from this creature during cleanup steps": asked of the
            // permanent itself, whoever's turn it is.
            (Governed::RemoveDamageInCleanup(Objects::This), When::Never) => {
                for_controller(RuleKind::KeepsDamage)
            }
            // "It can't phase in for as long as ..." as a resolved effect on each permanent it names,
            // asked of each phased-out permanent as an untap step begins.
            (Governed::CantPhaseIn(Objects::Target(_) | Objects::Those), When::Never) => {
                for_controller(RuleKind::CantPhaseIn)
            }
            // "This token can't be sacrificed": asked of the permanent itself wherever one is
            // offered or taken for a sacrifice, and is for "you" or for nobody.
            // "It can't be regenerated this turn" as a resolved effect on each permanent it
            // names, asked as a destruction would use a regeneration shield on it.
            (Governed::Regenerate(Objects::Target(_) | Objects::Those), When::Never) => {
                for_controller(RuleKind::CantBeRegenerated)
            }
            (Governed::BeSacrificed(Objects::This), When::Never) => {
                for_controller(RuleKind::CantBeSacrificed)
            }
            // "Enchanted creature ... can't become suspected": asked of the creature, or of the
            // Aura on it, as an instruction would suspect it, and is for "you" or for nobody.
            (Governed::BecomeSuspected(Objects::This | Objects::AttachedTo), When::Never) => {
                for_controller(RuleKind::CantBecomeSuspected)
            }
            (Governed::Crew(Objects::This | Objects::AttachedTo), When::Never) => {
                for_controller(RuleKind::CantCrew)
            }
            (Governed::Transform(permanents), When::Never) => {
                super::permanents::of_transforming(permanents).and_then(for_controller)
            }
            // "Umbra armor": asked of the Aura itself as what it enchants would be destroyed.
            (Governed::UmbraArmor(Objects::This), When::AsUsual) => {
                for_controller(RuleKind::UmbraArmor)
            }
            // "Players can't untap more than one nonbasic land during their untap steps": the filter
            // is of permanents on the battlefield, read for the controller of the one that says it.
            (Governed::UntapAtMost { permanents, limit }, When::Never) if limit > 0 => {
                if !of_a_permanent(permanents) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::UntapLimit)
            }
            // "As long as enchanted creature is face down, it can't be turned face up": asked of
            // the Aura on the permanent, and is for "you" or for nobody.
            (Governed::TurnFaceUp(Objects::AttachedTo), When::Never) => {
                for_controller(RuleKind::CantTurnFaceUp)
            }
            // "The Aetherspark can't be attacked": asked of the planeswalker itself.
            (Governed::BeAttacked(Objects::This), When::Never) => {
                for_controller(RuleKind::CantBeAttacked)
            }
            // "They can't attack you or planeswalkers you control this turn": of the player a
            // resolving effect protects, whoever attacks.
            (Governed::BeAttackedWithPlaneswalkers, When::Never) => {
                for_controller(RuleKind::CantBeAttackedWithPlaneswalkers)
            }
            // "Permanents your opponents control can't be turned face up": of the permanents a
            // filter accepts, read for the controller of the one that says it.
            (
                Governed::TurnFaceUp(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                When::Never,
            ) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::CantTurnFaceUp)
            }
            // "The legend rule doesn't apply to Spiders you control": of the permanents a filter
            // accepts on the battlefield, read for the controller of the one that says it.
            (
                Governed::LegendRule(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                When::Never,
            ) => {
                if filter.needs_a_resolution() || filter.reads_source_power() {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::NoLegendRule)
            }
            // "Each creature you control ... stations permanents using its toughness": of a
            // creature that may have left by the time the ability resolves.
            (
                Governed::StationsWith {
                    creatures:
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter,
                        },
                    by: Assigns::Toughness,
                },
                When::AsUsual,
            ) => {
                if !filter.reads_last_known_row() {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::StationsWith)
            }
            // "This creature saddles Mounts and crews Vehicles as though its power were 2 greater":
            // its controller pays the cost, so the change is asked of the creature itself.
            (
                Governed::CrewsWith {
                    creatures: Objects::This,
                    ..
                },
                When::AsUsual,
            ) => for_controller(RuleKind::CrewsWith),
            // "Untap this artifact during each other player's untap step": of the permanent itself
            // or of the permanents a filter accepts, read for its controller.
            (
                Governed::UntapDuringUntapStepOf {
                    objects:
                        Objects::This
                        | Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        },
                    players: Players::EachOpponent,
                },
                When::AsUsual,
            ) => for_controller(RuleKind::UntapsInOthersStep),
            // "You draw a card during each opponent's draw step."
            (Governed::DrawDuringDrawStepOf(Players::EachOpponent), When::AsUsual) => {
                for_controller(RuleKind::DrawsInOthersStep)
            }
            // "Cards in graveyards can't be the targets of spells or abilities."
            (Governed::TargetGraveyardCards, When::Never) => {
                for_players(RuleKind::CantTargetGraveyardCards)
            }
            // "If a triggered ability of an Ally you control triggers, ...": each filter is of a
            // permanent, read for the controller of the one that says it.
            (Governed::TriggersAgain { sources, cause, .. }, When::AsUsual) => {
                let permanents = cause.filter();
                // "Another creature you control of the chosen type": the type that the permanent
                // that says it chose.
                let sources_read = if let TriggerSources::Permanents(filter) = sources {
                    of_a_permanent_or_the_chosen_type(filter)
                } else {
                    sources
                        .filter()
                        .is_none_or(|&filter| of_a_permanent(filter))
                };
                if !sources_read || !permanents.is_none_or(|&filter| of_a_permanent(filter)) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::TriggersAgain)
            }
            // "Artifacts and creatures entering don't cause abilities to trigger.": of a permanent
            // that entered, read for the controller of the one that says it.
            (Governed::EnteringCausesNoTriggers(filter), When::AsUsual) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::EnteringCausesNoTriggers)
            }
            (Governed::DyingCausesNoTriggers(filter), When::AsUsual) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::DyingCausesNoTriggers)
            }
            // "Permanents entering don't cause abilities of permanents your opponents control to
            // trigger.": of what entered and of the permanent with the triggered ability.
            (Governed::EnteringCausesNoTriggersOf { entering, sources }, When::AsUsual) => {
                if !of_a_permanent(entering) || !of_a_permanent(sources) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::EnteringCausesNoTriggersOf)
            }
            (Governed::OfPermanents { permanents, rule }, When::AsUsual) => {
                of_permanents(permanents, rule).and_then(for_controller)
            }
            // A resolving effect may say it of the player it targets.
            (Governed::GetCounters(_) | Governed::GetAnyCounters, When::Never) => {
                if matches!(rule.players, Players::Target(_)) {
                    return Ok(RuleKind::CantGetCounters);
                }
                for_players(RuleKind::CantGetCounters)
            }
            (Governed::MoreSpellsThisTurn(_), When::Never) => for_controller(RuleKind::SpellCap),
            (Governed::VentureCap(_), When::Never) => for_players(RuleKind::VentureCap),
            (
                Governed::CastExiledWithThis { .. }
                | Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::PlayExiledWithThis,
                When::AsUsual,
            ) => for_controller(RuleKind::CastExiledWithThis),
            // Of the face being cast, so of what a spell is alone.
            (Governed::CastOwnedExiledWithThis { spells, .. }, When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::CastExiledWithThis)
            }
            (
                Governed::PlayFromExile { cards, .. }
                | Governed::CastFromExile { cards, .. }
                | Governed::PlayFromExileOnceEachTurn { cards, .. },
                When::AsUsual,
            ) => {
                if !of_a_permanent(cards) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::PlayFromExile)
            }
            (Governed::BlockAnyNumber(Objects::This | Objects::Target(_)), When::AsUsual) => {
                for_controller(RuleKind::BlockAnyNumber)
            }
            (
                what @ (Governed::BlockAdditional(..) | Governed::BlockAdditionalAmount(..)),
                When::AsUsual,
            ) => of_more_blocks(what).and_then(for_controller),
            // Its controller declares the attack (see CR 508.1a), so the change is asked of the
            // creature, and is for "you" or for nobody.
            (
                Governed::Attack(
                    Objects::This | Objects::Target(_) | Objects::Those | Objects::AttachedTo,
                )
                // "This creature can't attack or block.", "Enchanted creature ..." and "Target
                // creature ...": the table lists it with the bans on blocking too
                // (`RuleChanges::number`).
                | Governed::AttackOrBlock(
                    Objects::This | Objects::AttachedTo | Objects::Target(_),
                ),
                When::Never,
            ) => for_controller(RuleKind::CantAttack),
            // "Creatures you control can't attack": the filter says whose creatures, read for
            // the controller of the permanent with the ability, so the change is for "you".
            (
                Governed::Attack(Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }),
                When::Never,
            ) => for_controller(RuleKind::CreaturesCantAttack),
            // "Each creature that's enchanted by an Aura you control can't attack you or
            // planeswalkers you control": the filter is read for the player protected.
            (
                Governed::AttackYouOrYourPlaneswalkers(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                When::Never,
            ) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::CantAttackYou)
            }
            // "This creature can't attack its owner".
            (Governed::AttackItsOwner(Objects::This), When::Never) => {
                for_controller(RuleKind::CantAttackYou)
            }
            (
                Governed::ActivateAbilities {
                    sources: AbilitySources::Named(Named::Chosen),
                    mana_abilities,
                },
                When::Never,
            ) => for_players(if mana_abilities {
                RuleKind::CantActivateNamedMana
            } else {
                RuleKind::CantActivateNamed
            }),
            // The permanents a filter accepts: with their mana abilities, which finding mana
            // sources asks of its own kind, or without.
            (
                Governed::ActivateAbilities {
                    sources: AbilitySources::Matching(filter),
                    mana_abilities,
                },
                When::Never,
            ) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                for_players(if mana_abilities {
                    RuleKind::CantActivateMana
                } else {
                    RuleKind::CantActivateFiltered
                })
            }
            // "Its activated abilities can't be activated", of the permanent an Aura is attached
            // to: read, as a filter is, of the permanent that makes the change.
            (
                Governed::ActivateAbilities {
                    sources:
                        AbilitySources::AttachedTo
                        | AbilitySources::ChosenPermanent
                        | AbilitySources::InZone(_),
                    mana_abilities,
                },
                When::Never,
            ) => for_players(if mana_abilities {
                RuleKind::CantActivateMana
            } else {
                RuleKind::CantActivateFiltered
            }),
            // "Enchanted player can't activate abilities that aren't mana or loyalty abilities."
            (Governed::ActivateAbilitiesExceptManaAndLoyalty(AbilitySources::Any), When::Never)
                if supported_players || rule.players == Players::Enchanted =>
            {
                Ok(RuleKind::CantActivateExceptLoyalty)
            }
            // "Its activated abilities can't be activated for as long as it remains tapped": asked of
            // the permanent a resolving effect named, whoever would activate them.
            (Governed::ActivateAbilitiesOf(_), When::Never) => {
                if matches!(rule.players, Players::EachPlayer) {
                    Ok(RuleKind::CantActivateOn)
                } else {
                    Err(Unchecked::Players)
                }
            }
            (Governed::AbilityCosts(cost) | Governed::AbilityCostsBy { cost, .. }, when) => {
                of_ability_cost(cost, when).and_then(for_players)
            }
            (Governed::UnlockCosts(SpellCost::Less(_) | SpellCost::More(_)), When::AsUsual) => {
                for_players(RuleKind::UnlockCost)
            }
            // "That creature's owner can't cast spells with the same name as that creature": of the
            // owner that the resolving effect finds.
            (Governed::CastNamed(vellum_card::Named::FirstTarget), When::Never)
                if matches!(rule.players, Players::OwnerOf(Objects::Target(_))) =>
            {
                Ok(RuleKind::CantCastNamed)
            }
            (Governed::CastNamed(_), When::Never) => for_players(RuleKind::CantCastNamed),
            // Whoever would counter it, the change is asked of the spell, and is for every
            // player or for nobody.
            (Governed::Counter(Objects::This), When::Never) => {
                if matches!(rule.players, Players::EachPlayer) {
                    Ok(RuleKind::CantBeCountered)
                } else {
                    Err(Unchecked::Players)
                }
            }
            (
                Governed::Counter(Objects::All {
                    zone: Zone::Stack,
                    filter,
                }),
                When::Never,
            ) => {
                // Only a spell already on the stack can distinguish a cast from a copy.
                let accepts = |part: Filter| part == Filter::WasCast || of_a_spells_characteristics(part);
                let supported = if let Filter::All(parts) = filter {
                    parts.iter().copied().all(accepts)
                } else {
                    accepts(filter)
                };
                if !supported {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::SpellsCantBeCountered)
            }
            (Governed::CounterAny, When::Never) => for_players(RuleKind::SpellsCantBeCountered),
            (Governed::PreventDamage { .. } | Governed::PreventDamageBy { .. }, When::Never)
                if matches!(rule.players, Players::EachPlayer) =>
            {
                Ok(RuleKind::CantPreventDamage)
            }
            (Governed::PreventDamageBy { .. }, When::AsUsual)
                if matches!(rule.players, Players::EachPlayer) =>
            {
                Ok(RuleKind::PreventDamageBy)
            }
            // A resolving effect may also change a rule for the player it targets or the one an
            // event named: "Target player can't gain life for the rest of the game", "that
            // player can't gain life for the rest of the game".
            (Governed::Player(_), When::AsUsual)
                if supported_players
                    || matches!(rule.players, Players::Target(_) | Players::ThatPlayer) =>
            {
                Ok(RuleKind::Player)
            }
            (Governed::PlayerProtection(_), When::AsUsual) => for_players(RuleKind::Player),
            (Governed::LoyaltyCosts(_), When::AsUsual) => for_players(RuleKind::LoyaltyCost),
            (Governed::ExtraLoyaltyActivations(1..), When::AsUsual) => {
                for_players(RuleKind::ExtraLoyaltyActivations)
            }
            (Governed::ExtraDevotion(_), When::AsUsual) => for_players(RuleKind::ExtraDevotion),
            // "Enchanted player can't gain life.": of the player the Aura is attached to now,
            // which only its static ability says (`number_for`).
            (Governed::Player(_), When::AsUsual) if matches!(rule.players, Players::Enchanted) => {
                Ok(RuleKind::Player)
            }
            (
                Governed::CantSearchLibraryByOpponents | Governed::CantCauseDiscardOrSacrifice
                | Governed::SearchLibraries | Governed::Ignored,
                _,
            ) => super::targeting::of_restriction_or_ignored(rule),
            // Whoever controls the source, so it is for every player.
            (Governed::TargetedBySource(..), _)
                if !matches!(rule.players, Players::EachPlayer) =>
            {
                Err(Unchecked::Players)
            }
            (Governed::TargetedBySource(..), _) => of_targeting(rule.what, rule.when),
            (Governed::CantTargetWithAbilities(objects), when) => {
                super::targeting::of_abilities(objects, when).and_then(for_players)
            }
            (
                Governed::IgnoreHexproof(_)
                | Governed::TriggerWard(_)
                | Governed::CantBeTargetedByOpponents(_)
                | Governed::CantBeTargetedByOpponentsSpells { .. }
                | Governed::IgnoreOpponentHexproof
                | Governed::IgnoreOpponentHexproofFor(_),
                _,
            ) => of_targeting(rule.what, rule.when).and_then(for_controller),
            (
                Governed::MustBlock(_)
                | Governed::MustBeBlocked(_)
                | Governed::RequireBlock { .. }
                | Governed::BeBlocked(_)
                | Governed::BlockedBy { .. }
                | Governed::BlocksOnly { .. }
                | Governed::BlocksIfAble { .. }
                | Governed::ReachAgainst(..)
                | Governed::AttackDespiteDefender(_)
                | Governed::AssignsCombatDamage { .. }
                | Governed::MustAttack(_)
                | Governed::BlocksAnyIfAble(_)
                | Governed::AttacksPlayerIfAble(_)
                | Governed::AttacksPermanentIfAble(..)
                | Governed::AttacksOthersIfAble(_)
                | Governed::MustAttackYouOrPlaneswalkers
                | Governed::Goaded
                | Governed::Alone { .. }
                | Governed::CombatLimit { .. }
                | Governed::AttackCost(_)
                | Governed::AttackCostWithPlaneswalkers(_)
                | Governed::AttackCostPart { .. }
                | Governed::BlockCost(_)
                | Governed::CombatCostOn(_, _)
                | Governed::ChooseBlocks(_),
                _,
            ) => of_combat(rule),
            (
                Governed::TakeStep(TurnStep::Untap | TurnStep::Upkeep | TurnStep::Draw),
                When::Never,
            ) => for_players(RuleKind::SkipStep),
            (
                Governed::SpendAsAnyColor(_) | Governed::SpendAnyTypeToActivate(Objects::This),
                When::AsUsual,
            ) => for_controller(RuleKind::SpendAsAnyColor),
            (Governed::Equip(EquipRule::Timing), When::AsInstant) => {
                for_controller(RuleKind::EquipAsInstant)
            }
            (Governed::Equip(EquipRule::FirstIsFree | EquipRule::FirstEachTurnIsFree), When::AsUsual) => {
                for_controller(RuleKind::FirstEquipIsFree)
            }
            (Governed::SpendAnyTypeToCast(spells), When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::SpendAnyTypeToCast)
            }
            (Governed::SpendAsAnyColorForAnything, When::AsUsual) => {
                for_controller(RuleKind::SpendAsAnyColorForAnything)
            }
            (Governed::SpendAsAnyColorToCast(spells), When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::SpendAsAnyColorToCast)
            }
            (Governed::MaximumHandSize(_), When::AsUsual) => for_players(RuleKind::MaximumHandSize),
            (Governed::ExtraLandPlays(n), When::AsUsual) if n > 0 => {
                for_players(RuleKind::ExtraLandPlays)
            }
            (Governed::PlayLands, When::Never) => for_players(RuleKind::CantPlayLands),
            (Governed::PayLifeFromLibrary, When::AsUsual) => for_players(RuleKind::PayLife),
            (Governed::PlayLandsFrom(Zone::Graveyard), When::Never) => {
                for_players(RuleKind::CantCastFromZone)
            }
            (Governed::PlayLandsFrom(Zone::Graveyard | Zone::Library), When::AsUsual) => {
                for_players(RuleKind::PlayLandsFrom)
            }
            // The filter is read of the land card's own characteristics, as a spell's is.
            (
                Governed::PlayMatchingLandsFrom {
                    zone: Zone::Graveyard | Zone::Library,
                    lands,
                },
                When::AsUsual,
            ) => {
                if !of_a_spells_characteristics(lands) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::PlayLandsFrom)
            }
            (Governed::CastFromLibraryTop { spells, .. }, When::AsUsual) => {
                if !of_library_casts_or_the_chosen_type(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::CastFromLibraryTop)
            }
            (
                Governed::CastFromLibraryTopOnceEachTurn { spells },
                When::AsUsual,
            ) => {
                if !of_library_casts(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::CastFromLibraryTop)
            }
            (Governed::CastFromLibraryTopWithParts { spells, parts }, When::AsUsual) => {
                if !paid_beside(spells, parts) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::CastFromLibraryTop)
            }
            (Governed::PlotFromLibraryTop, When::AsUsual) => {
                for_players(RuleKind::PlotFromLibraryTop)
            }
            (Governed::PlayOpponentLibraryTop { .. }, When::AsUsual) => {
                for_players(RuleKind::PlayOpponentLibraryTop)
            }
            // Life is paid as the spell becomes cast, and forage with the spell's other parts.
            (Governed::CastFromGraveyard { spells, parts, .. }, When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                let forage = matches!(parts, [part] if part.is_forage()
                    && part.alternatives().len() == usize::from(AddedGrant::MOST_WAYS));
                if !matches!(parts, [] | [CostPart::Life(_)]) && !forage {
                    return Err(Unchecked::Rule);
                }
                for_players(RuleKind::CastFromGraveyard)
            }
            // For the card's own costs, and one cast, which a resolved effect's entry counts.
            (
                Governed::CastOnceFromGraveyard { spells, .. }
                | Governed::CastFromOwnGraveyardExiling(spells)
                | Governed::CastFromAnyGraveyard { spells, .. },
                When::AsUsual,
            ) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::CastFromGraveyard)
            }
            // A change to players said with a time, other permanents' loyalty abilities, attacks
            // or blocks, a restriction to the timing the rules have already, a change to when a
            // creature attacks or blocks, mana abilities or the timing of named sources'
            // abilities, countering spells other than the one it is on, a change to what a spell
            // costs said with a change to when it is cast.
            (
                Governed::ActivateLoyaltyAbilities(_)
                | Governed::Block(_)
                | Governed::UntapInUntapStep(_)
                | Governed::BlockAnyNumber(_)
                | Governed::BlockAdditional(..)
                | Governed::BlockAdditionalAmount(..)
                | Governed::Attack(_)
                | Governed::AttackOrBlock(_)
                | Governed::AttackYouOrYourPlaneswalkers(_)
                | Governed::AttackItsOwner(_)
                | Governed::ActivateAbilities { .. }
                | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
                | Governed::ActivateAbilitiesOf(_)
                | Governed::CastNamed(_)
                | Governed::CastFromZone { .. }
                | Governed::PlayFromZone { .. }
                | Governed::EnterFromZone { .. }
                | Governed::SpellCap { .. }
                | Governed::Counter(_)
                | Governed::SpellCosts { .. }
                | Governed::AlternativeCost { .. }
                | Governed::GrantWarp { .. }
                | Governed::CastFreeOnceEachTurn { .. }
                | Governed::CollectEvidenceInstead { .. }
                | Governed::KeyedCost { .. }
                | Governed::GrantPayment { .. }
                | Governed::LifeForMana(_)
                | Governed::LifeForLess { .. }
                | Governed::PayLifeToCastOrActivate
                | Governed::ForbidManaLifeAndNonlandSacrifice
                | Governed::ManaAbilitiesCostLife { .. }
                | Governed::GrantEmerge { .. }
                | Governed::GrantMadness(_)
                | Governed::Player(_)
                | Governed::PlayerProtection(_)
                | Governed::LoyaltyCosts(_)
                | Governed::ExtraLoyaltyActivations(_)
                | Governed::ExtraDevotion(_)
                | Governed::CounterAny
                | Governed::DrawDuringDrawStepOf(_)
                | Governed::TargetGraveyardCards
                | Governed::PreventDamage { .. }
                | Governed::PreventDamageBy { .. }
                | Governed::TakeStep(_)
                | Governed::MaximumHandSize(_)
                | Governed::UnlockCosts(_)
                | Governed::ExtraLandPlays(_)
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
                | Governed::VentureCap(_)
                | Governed::MoreSpellsThisTurn(_)
                | Governed::CastExiledWithThis { .. }
                | Governed::CastOwnedExiledWithThis { .. }
                | Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::PlayExiledWithThis
                | Governed::CastFromLibraryTop { .. }
                | Governed::CastFromLibraryTopOnceEachTurn { .. }
                | Governed::CastFromLibraryTopWithParts { .. }
                | Governed::PlotFromLibraryTop
                | Governed::PlayOpponentLibraryTop { .. }
                | Governed::CastFromGraveyard { .. }
                | Governed::CastOnceFromGraveyard { .. }
                | Governed::CastFromOwnGraveyardExiling(_)
                | Governed::CastFromAnyGraveyard { .. }
                | Governed::SpendAsAnyColor(_)
                | Governed::SpendAnyTypeToCast(_)
                | Governed::SpendAnyTypeToActivate(_)
                | Governed::Equip(_)
                | Governed::SpendAsAnyColorToCast(_)
                | Governed::SpendAsAnyColorForAnything
                | Governed::PlayFromExile { .. }
                | Governed::CastFromExile { .. }
                | Governed::PlayFromExileOnceEachTurn { .. }
                | Governed::LegendRule(_)
                | Governed::RemoveDamageInCleanup(_)
                | Governed::BeSacrificed(_)
                | Governed::Regenerate(_)
                | Governed::CantPhaseIn(_)
                | Governed::BecomeSuspected(_)
                | Governed::Crew(_)
                | Governed::Transform(_)
                | Governed::SpellXAtMost(_)
                | Governed::CantTargetWhenCasting(_)
                | Governed::UmbraArmor(_)
                | Governed::UntapAtMost { .. }
                | Governed::TurnFaceUp(_)
                | Governed::BeAttacked(_)
                | Governed::BeAttackedWithPlaneswalkers
                | Governed::StationsWith { .. }
                | Governed::CrewsWith { .. },
                _,
            ) => Err(Unchecked::Rule),
        }
    }
}
