//! Which [`RuleKind`] each rule change a card says is ([`RuleKind::of`]).
//!
//! Implements: none. Classifies rule changes described by card definitions.

mod counter;
mod exiled;
mod plays;
mod triggers;
mod untap;

use vellum_card::{
    AbilitySources, Assigns, Governed, Group, Objects, Players, RuleChange, SpellCost, When, Zone,
};

use super::{
    RuleKind, Unchecked, of_a_permanent, of_a_permanent_or_an_amount, of_a_spells_characteristics,
    of_ability_cost, of_casting, of_combat, of_cost, of_more_blocks, of_permanents, of_targeting,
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
        // `kind` for the spells or cards that a filter accepts by their own characteristics.
        let of_spells = |spells, kind| {
            of_a_spells_characteristics(spells)
                .then_some(kind)
                .ok_or(Unchecked::Filter)?
        };
        match (rule.what, rule.when) {
            (Governed::CastFromZone { zones, spells }, When::Never) if !zones.is_empty() => {
                of_spells(spells, for_players(RuleKind::CantCastFromZone))
            }
            // To play a card is to play it as a land or cast it as a spell (see CR 701.18b). Casts
            // are stopped as those of `CastFromZone` are, and land plays ask for this by itself.
            (Governed::PlayFromZone { zones }, When::Never) if !zones.is_empty() => {
                for_players(RuleKind::CantCastFromZone)
            }
            (Governed::EnterFromZone { from, .. }, When::Never) if !from.is_empty() => {
                for_players(RuleKind::CantEnterFromZone)
            }
            (Governed::SpellCap { spells, .. }, When::Never) => {
                super::spell_cap::of_spell_cap(rule.players, spells)
            }
            // The mark for your next spell of a kind, which permits nothing
            // ([`vellum_card::NextSpellFlash`], [`vellum_card::effect::storm_spells`]).
            (Governed::CastSpells(filter), When::AsUsual) if rule.players == Players::You => {
                if of_a_spells_characteristics(filter) {
                    Ok(RuleKind::CastMarked)
                } else {
                    Err(Unchecked::Filter)
                }
            }
            (Governed::CastSpells(filter), when) => of_casting(
                filter,
                when,
                super::combat::cast_spells_players_allowed(rule.players, when, supported_players),
            ),
            // Each permanent remembers its own use, so once each turn is for "you".
            (
                Governed::AlternativeCost {
                    once_each_turn: true,
                    ..
                }
                | Governed::CastFreeOnceEachTurn { .. }
                | Governed::LifeForManaValueOnce { .. },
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
                | Governed::GrantEvoke { filter: spells, .. }
                | Governed::CastFreeOnceEachTurn { spells, .. }
                | Governed::LifeForManaValueOnce { spells, .. }
                | Governed::CollectEvidenceInstead { spells, .. }
                | Governed::PayManaValueInstead(spells),
                When::AsUsual,
            ) => {
                of_spells(spells, for_players(RuleKind::KeyedCost))
            }
            (
                Governed::GrantPayment { .. }
                | Governed::GrantCastAbility { .. }
                | Governed::GrantFirstCastAbility { .. }
                | Governed::GrantFirstCastKeyword { .. },
                When::AsUsual,
            ) => {
                super::grants::of_payment(rule.what).and_then(for_players)
            }
            (Governed::LifeForMana(_), When::AsUsual) => for_players(RuleKind::LifeForMana),
            (Governed::PayLifeForMana { .. }, When::AsUsual) => {
                for_players(RuleKind::PayLifeForMana)
            }
            // Each permanent that says it offers it once, so it is asked of the permanents.
            (Governed::LifeForLess { spells, .. }, When::AsUsual) => {
                of_spells(spells, for_controller(RuleKind::LifeForLess))
            }
            (
                Governed::ForbidManaLifeAndNonlandSacrifice
                | Governed::ForbidLifeAndCreatureSacrifice,
                When::Never,
            ) => {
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
            (
                Governed::GrantEmerge { spells: cards }
                | Governed::GrantMadness(cards)
                | Governed::GrantRebound(cards)
                | Governed::GrantSplitSecond(cards)
                | Governed::GrantConspire(cards)
                | Governed::GrantConspireFrom { spells: cards, .. }
                | Governed::GrantCasualty { spells: cards, .. }
                | Governed::GrantOffspring { spells: cards, .. }
                | Governed::PayMoreForCounters { spells: cards, .. }
                | Governed::GrantReplicate(cards)
                | Governed::GrantReplicateCost { spells: cards, .. },
                When::AsUsual,
            ) => {
                if !of_a_spells_characteristics(cards) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::giving_keyword(&rule.what))
            }
            // Only its controller activates a permanent's abilities (see CR 606.3), so the
            // change is asked of the permanent, and is for "you" or for nobody.
            (Governed::ActivateLoyaltyAbilities(planeswalkers), When::AsInstant) => {
                super::permanents::of_loyalty_timing(planeswalkers).and_then(for_controller)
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
                if !of_a_permanent_or_an_amount(filter)
                    && !super::filters::of_a_permanent_beside_a_target(filter)
                    && !super::filters::of_a_permanent_or_the_chosen_parity(filter)
                {
                    return Err(Unchecked::Filter);
                }
                // "Creatures controlled by that player": read for the target or for its controller,
                // or for the player a trigger is about, as a reflexive ability of an attack
                // trigger says it of the defending player.
                if let Players::Target(_)
                | Players::ControllerOf(Objects::Target(_))
                | Players::ThatPlayer = rule.players
                {
                    return Ok(RuleKind::CantBlock);
                }
                for_controller(RuleKind::CantBlock)
            }
            // Which permanents untap in an untap step.
            (
                Governed::UntapInUntapStep(_)
                | Governed::UntapAtMost { .. }
                | Governed::UntapOnlyChosenType(_)
                | Governed::CantUntap(_),
                _,
            ) => untap::of(rule),
            // "Damage isn't removed from this creature during cleanup steps": of the permanent itself.
            (Governed::RemoveDamageInCleanup(Objects::This), When::Never) => {
                for_controller(RuleKind::KeepsDamage)
            }
            // "It can't phase in for as long as ...", "Permanents can't phase in.": asked at untap.
            (Governed::CantPhaseIn(objects), When::Never) => {
                super::permanents::of_phasing_in(objects).and_then(for_controller)
            }
            // "It can't be regenerated this turn": a resolved effect, asked of each it names.
            (Governed::Regenerate(Objects::This | Objects::Target(_) | Objects::Those), When::Never) => {
                for_controller(RuleKind::CantBeRegenerated)
            }
            // Asked of each creature marked as the target of the effect deals it damage.
            (what, When::Never) if what.is_about_what_the_target_damages() => {
                for_controller(RuleKind::CantBeRegenerated)
            }
            // "Enchanted creature ... can't become suspected": asked of it, or of its Aura.
            (Governed::BecomeSuspected(Objects::This | Objects::AttachedTo), When::Never) => {
                for_controller(RuleKind::CantBecomeSuspected)
            }
            (Governed::Crew(Objects::This | Objects::AttachedTo), When::Never) => {
                for_controller(RuleKind::CantCrew)
            }
            (Governed::Transform(_) | Governed::BeSacrificed(_), When::Never) => {
                super::permanents::of_transform_or_sacrifice(rule.what).and_then(for_controller)
            }
            // "Umbra armor": asked of the Aura itself as what it enchants would be destroyed.
            (Governed::UmbraArmor(Objects::This), When::AsUsual) => {
                for_controller(RuleKind::UmbraArmor)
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
            // "Creatures can't attack a player unless that player cast a spell ...": read for each
            // defending player as attackers are declared.
            (Governed::PlayerBeAttacked, When::Never)
                if matches!(rule.players, vellum_card::Players::EachPlayer) =>
            {
                Ok(RuleKind::CantAttackYou)
            }
            // "They can't attack you or planeswalkers you control": of the player protected.
            (
                Governed::BeAttackedWithPlaneswalkers
                | Governed::PlayerBeAttacked
                | Governed::CantAttackMatchingPlaneswalkers { .. },
                When::Never,
            ) => {
                for_controller(RuleKind::PlayerCantBeAttacked)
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
            // "Sulu stations Spacecraft as though his power were tripled": of the creature itself.
            (
                Governed::StationsWithPowerTimes {
                    creatures: Objects::This,
                    ..
                },
                When::AsUsual,
            ) => for_controller(RuleKind::StationsWith),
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
            (Governed::TargetWithSpellsOrActivated, When::Never) => {
                for_players(RuleKind::CantTargetWithSpellsOrActivated)
            }
            (Governed::TapOthersLandsForMana, When::AsUsual) => {
                for_players(RuleKind::TapsOthersLands)
            }
            // Which events cause triggered abilities to trigger again, or not at all.
            (
                what @ (Governed::TriggersAgain { .. }
                | Governed::EnteringCausesNoTriggers(_)
                | Governed::DyingCausesNoTriggers(_)
                | Governed::EnteringCausesNoTriggersOf { .. }),
                When::AsUsual,
            ) => triggers::kind(what).and_then(for_controller),
            (Governed::OfPermanents { permanents, rule }, When::AsUsual) => {
                of_permanents(permanents, rule).and_then(for_controller)
            }
            (Governed::RemoveCounters { on, .. }, When::Never) => {
                super::permanents::remove_counters(on).and_then(for_controller)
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
                what @ (Governed::CastExiledWithThis { .. }
                | Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::PlayExiledWithThis
                | Governed::LinkedCast(_)
                | Governed::PlayExiledWithThisForLess(_)
                | Governed::PlayOneExiledWithThis
                | Governed::CastOncePerType(_)
                | Governed::LookAtExiledWithThis
                | Governed::CastOwnedExiledWithThis { .. }
                | Governed::PlayFromExile { .. }
                | Governed::CastFromExile { .. }
                | Governed::PlayFromExileOnceEachTurn { .. }),
                When::AsUsual,
            ) => exiled::kind(what).and_then(for_controller),
            // Asked of each player it applies to, of the cards that player exiled or doesn't own.
            (
                Governed::PlayOwnExiledWithThis
                | Governed::PlayOwnExiledThisTurn
                | Governed::OneForeignCastFromLinkedExile
                | Governed::LinkedPlayOnOwnTurn,
                When::AsUsual,
            ) => for_players(RuleKind::CastExiledWithThis),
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
            ) => super::combat::of_creatures_cant_attack(rule.players, supported_players),
            // "Each creature that's enchanted by an Aura you control can't attack you or
            // planeswalkers you control": the filter is read for the player protected.
            (
                Governed::AttackYouOrYourPlaneswalkers(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                })
                | Governed::AttackYouOrYourPermanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                })
                | Governed::AttackYou(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                When::Never,
            ) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                super::combat::of_creatures_cant_attack_you(rule)
            }
            // "Each of those creatures can't attack you ...": started on each with "you" beside it.
            // "Enchanted creature can't attack you ...": read of what the Aura is attached to.
            (
                Governed::AttackYouOrYourPlaneswalkers(
                    Objects::Target(_) | Objects::Those | Objects::AttachedTo,
                )
                | Governed::AttackYouOrYourPermanents(Objects::Target(_) | Objects::Those)
                | Governed::AttackPlayersOrPlaneswalkers(
                    Objects::This | Objects::Target(_) | Objects::Those,
                    _,
                )
                | Governed::AttackItsOwner(Objects::This)
                | Governed::AttackItsOwnerOrPlaneswalkers(Objects::This)
                | Governed::CannotRepeatDefender
                // "You can't attack that player": of "you", whose creatures are kept from attacking.
                | Governed::AttackPlayer(_),
                When::Never,
            ) => {
                for_controller(RuleKind::CantAttackYou)
            }
            (
                Governed::ActivateAbilities {
                    sources,
                    mana_abilities,
                },
                When::Never,
            ) => super::activation::of_ban(rule.players, supported_players, sources, mana_abilities),
            // "Enchanted player can't activate abilities that aren't mana or loyalty abilities."
            (Governed::ActivateAbilitiesExceptManaAndLoyalty(AbilitySources::Any), When::Never)
                if supported_players || rule.players == Players::Enchanted =>
            {
                Ok(RuleKind::CantActivateExceptLoyalty)
            }
            (Governed::ActivateTapAbilities(sources), When::Never) => {
                super::activation::of_tap_ban(rule.players, sources)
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
            (Governed::AbilityCostPart { cost, part }, When::AsUsual)
                if part.adds_to_abilities().is_some_and(|chosen| {
                    !chosen.filter.needs_a_resolution() && !chosen.filter.reads_source_power()
                }) =>
            {
                of_ability_cost(cost, When::AsUsual)?;
                for_players(RuleKind::AbilityCostPart)
            }
            (Governed::UnlockCosts(SpellCost::Less(_) | SpellCost::More(_)), When::AsUsual) => {
                for_players(RuleKind::UnlockCost)
            }
            (Governed::MorphCost(_), When::AsUsual) => for_players(RuleKind::MorphCost),
            // "That creature's owner can't cast spells with the same name as that creature": of the
            // owner that the resolving effect finds.
            (Governed::CastNamed(vellum_card::Named::FirstTarget), When::Never)
                if matches!(rule.players, Players::OwnerOf(Objects::Target(_))) =>
            {
                Ok(RuleKind::CantCastNamed)
            }
            // The names of permanents that a filter accepts, whatever kind of spell has them.
            (Governed::CastNamed(vellum_card::Named::NonbasicOfPermanent(_)), When::Never) => {
                Err(Unchecked::Filter)
            }
            (Governed::CastNamed(vellum_card::Named::OfPermanent(permanents)), When::Never)
                if !of_a_permanent(*permanents) =>
            {
                Err(Unchecked::Filter)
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
                what @ (Governed::Counter(Objects::All {
                    zone: Zone::Stack, ..
                })
                | Governed::CounterBy {
                    objects: Objects::All {
                        zone: Zone::Stack, ..
                    },
                    ..
                }),
                When::Never,
            ) => counter::of_spells(what)
                .and_then(|()| for_players(RuleKind::SpellsCantBeCountered)),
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
            (Governed::ExtraPowerUpActivations(1..), When::AsUsual) => {
                for_players(RuleKind::ExtraPowerUpActivations)
            }
            (Governed::ExtraDevotion(_), When::AsUsual) => for_players(RuleKind::ExtraDevotion),
            // "Enchanted player can't gain life.": of the player the Aura is attached to now,
            // which only its static ability says (`number_for`).
            // So is one of the player that a permanent chose as it entered.
            (Governed::Player(_), When::AsUsual)
                if matches!(rule.players, Players::Enchanted | Players::Chosen) =>
            {
                Ok(RuleKind::Player)
            }
            (
                Governed::CantSearchLibraryByOpponents
                | Governed::CantCauseDiscardOrSacrifice
                | Governed::CantCauseSacrifice
                | Governed::ProtectTokensFromOwnTriggers
                | Governed::SearchLibraries
                | Governed::ControlSearchAndExileFound
                | Governed::BlockSameSector
                | Governed::CycleCards
                | Governed::MayVoteAgain
                | Governed::ChooseVotes
                | Governed::EchoCostZero
                | Governed::LandDuringCascade
                | Governed::Ignored
                | Governed::EndedFor(_),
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
                | Governed::CantBeTargetedByOpponentsAbilities { .. }
                | Governed::CantBeTargetedBySpells { .. }
                | Governed::IgnoreOpponentHexproof
                | Governed::IgnoreOpponentHexproofFor(_),
                _,
            ) => of_targeting(rule.what, rule.when).and_then(for_controller),
            (
                Governed::MustBlock(_)
                | Governed::MustBeBlocked(_)
                | Governed::RequireBlock { .. }
                | Governed::MustBlockBy { .. }
                | Governed::BeBlocked(_)
                | Governed::BlockedBy { .. }
                | Governed::BlocksOnly { .. }
                | Governed::BlocksIfAble { .. }
                | Governed::ReachAgainst(..)
                | Governed::BlocksShadow(_)
                | Governed::BlockThoughTapped(_)
                | Governed::BlockDespiteLandwalk(_)
                | Governed::AttackDespiteDefender(_)
                | Governed::AttackDespiteDefenderAgainst(_)
                | Governed::AssignsCombatDamage { .. }
                | Governed::MustAttack(_)
                | Governed::BlocksAnyIfAble(_)
                | Governed::AttacksPlayerIfAble(_)
                | Governed::AttacksPermanentIfAble(..)
                | Governed::PlayersCreaturesAttackPermanentIfAble(_)
                | Governed::PlayersCreaturesAttackYouIfAble
                | Governed::BlocksByRandomPiles
                | Governed::AttacksOthersIfAble(_)
                | Governed::MustAttackYouOrPlaneswalkers
                | Governed::AllAttackIfAnyDoes
                | Governed::AttacksIfOthersAttack(_)
                | Governed::GoadedMatching(_)
                | Governed::Goaded
                | Governed::Alone { .. }
                | Governed::UnlessGreaterPower { .. }
                | Governed::UnlessOthers { .. }
                | Governed::OnlyAttacksAlone(_)
                | Governed::CombatLimit { .. }
                | Governed::AttackLimitAgainst(..)
                | Governed::AttackCost(_)
                | Governed::AttackCostWithPlaneswalkers(_)
                | Governed::AttackCostWithPlaneswalkersBy(_)
                | Governed::AttackCostAnywhereBy(_)
                | Governed::AttackTaxPerCounter
                | Governed::WalkerAttackTax(_)
                | Governed::AttackLifeCost { .. }
                | Governed::AttackNearest(_)
                | Governed::AttackHighestLifeOpponent
                | Governed::AttackCostPart { .. }
                | Governed::AttackOrBlockCostPart(_)
                | Governed::BlockCost(_)
                | Governed::BlockCostAgainst { .. }
                | Governed::BlockCostBy(_)
                | Governed::CombatCostOn(_, _)
                | Governed::AttackCostOn(_, _)
                | Governed::CombatCostOnBy(..)
                | Governed::ChooseBlocks(_)
                | Governed::ChooseAttackers(_),
                _,
            ) => of_combat(rule),
            (Governed::TakeStep(_) | Governed::TakePhase(_), When::Never) => {
                super::skipping::of_skip(rule, supported_players)
            }
            (
                Governed::SpendAsAnyColor(_)
                | Governed::SpendAnyTypeToActivate(_)
                | Governed::SpendColorAsAnyColor(..)
                | Governed::Equip(_)
                | Governed::SpendAnyTypeToCast(_)
                | Governed::SpendAsAnyColorForAnything
                | Governed::SpendOnlyAs { .. }
                | Governed::SpendAsAnyColorToCast(_)
                | Governed::MaximumHandSize(_)
                | Governed::ExtraLandPlays(_)
                | Governed::PlayLands
                | Governed::PlayLandsNamed(_)
                | Governed::PayLifeFromLibrary
                | Governed::PlayLandsFrom(_)
                | Governed::PlayMatchingLandsFrom { .. }
                | Governed::CastFromLibraryTop { .. }
                | Governed::CastFromLibraryTopOnceEachTurn { .. }
                | Governed::CastFromLibraryTopWithParts { .. }
                | Governed::CastFromLibraryTopWithHaste(_)
                | Governed::CastTopWithCounter { .. }
                | Governed::PlotFromLibraryTop
                | Governed::PlayOpponentLibraryTop { .. }
                | Governed::PlayFromHandOf { .. }
                | Governed::PlayOtherGraveyardsAsYours
                | Governed::CastFromGraveyard { .. }
                | Governed::CastFromGraveyardForLife(_)
                | Governed::GraveyardKeyed { .. }
                | Governed::CastOnceFromGraveyard { .. }
                | Governed::CastFromOwnGraveyardExiling(_)
                | Governed::CastTopOfOwnGraveyardExiling(_)
                | Governed::CastFromAnyGraveyard { .. },
                _,
            ) => plays::of_play(rule),
            // A change to players said with a time, other permanents' loyalty abilities, attacks
            // or blocks, a restriction to the timing the rules have already, a change to when a
            // creature attacks or blocks, mana abilities or the timing of named sources'
            // abilities, countering spells other than the one it is on, a change to what a spell
            // costs said with a change to when it is cast.
            (
                Governed::ActivateLoyaltyAbilities(_)
                | Governed::Block(_)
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
                | Governed::CastNamed(_)
                | Governed::CastFromZone { .. }
                | Governed::PlayFromZone { .. }
                | Governed::EnterFromZone { .. }
                | Governed::SpellCap { .. }
                | Governed::Counter(_)
                | Governed::CounterBy { .. }
                | Governed::SpellCosts { .. }
                | Governed::AlternativeCost { .. }
                | Governed::GrantWarp { .. }
                | Governed::GrantEvoke { .. }
                | Governed::PayManaValueInstead(_)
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
                | Governed::CounterAny
                | Governed::DrawDuringDrawStepOf(_)
                | Governed::TargetGraveyardCards
                | Governed::TargetWithSpellsOrActivated
                | Governed::TapOthersLandsForMana
                | Governed::PreventDamage { .. }
                | Governed::PreventDamageBy { .. }
                | Governed::TakeStep(_)
                | Governed::TakePhase(_)
                | Governed::UnlockCosts(_)
                | Governed::AbilityCostPart { .. }
                | Governed::MorphCost(_)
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
                | Governed::CountedAsNamedBySpell { .. }
                | Governed::CantTargetWhenCasting(_)
                | Governed::UmbraArmor(_)
                | Governed::TurnFaceUp(_)
                | Governed::BeAttacked(_)
                | Governed::BeAttackedWithPlaneswalkers
                | Governed::CantAttackMatchingPlaneswalkers { .. }
                | Governed::PlayerBeAttacked
                | Governed::AttackPlayer(_)
                | Governed::StationsWith { .. }
                | Governed::StationsWithPowerTimes { .. }
                | Governed::CrewsWith { .. },
                _,
            ) => Err(Unchecked::Rule),
        }
    }
}
