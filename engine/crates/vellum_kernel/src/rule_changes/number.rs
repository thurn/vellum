//! Numbering the rule changes named by a card and its mana riders.

use vellum_card::{
    Ability, AbilityKind, CANT_BE_COUNTERED, CardDef, Filter, Governed, Objects, RuleChange,
    SpellCost, TriggerSources, ZoneSet,
};

use crate::event::Replaces;

use super::filters::{
    of_a_permanent, of_a_permanent_beside_a_target, of_a_permanent_beside_those,
    of_a_permanent_or_an_amount, of_a_permanent_or_the_chosen_parity,
    of_a_permanent_or_the_chosen_type, reads_block_rule_source,
};
use super::{RuleChanges, RuleKind, Unchecked};

/// Numbers the rule changes the abilities of a card's faces name, or of the abilities they
/// grant, and gives [`Replaces::PLAYER_RULE_CHANGE`] if a static ability of it makes one for
/// players. Or the first of them the rules cannot check.
pub(crate) fn number(def: &CardDef, rules: &mut RuleChanges) -> Result<Replaces, Unchecked> {
    let mut mask = Replaces::NONE;
    for face in def.faces {
        for ability in face.abilities.iter().chain(face.grants) {
            mask |= named_by(ability, rules)?;
            if ability.layer().is_some_and(|spec| {
                spec.modifications
                    .contains(&vellum_card::Modification::GrantEncoreForManaValue)
            }) {
                mask |= named_by(&vellum_card::GRANTED_ENCORE_FOR_MANA_VALUE, rules)?;
            }
            // A land card's permission to be played from another zone, and a permanent's to play
            // a card from a graveyard, is no rule change, but
            // the land plays read it in the same place (see CR 116.2a).
            rules.changes_land_plays |= ability.self_play_zone().is_some()
                || ability.grants_each_type_from_graveyard()
                || ability.graveyard_play().is_some()
                || ability.plays_among_graveyards().is_some()
                || ability.plays_one_among_graveyard().is_some();
            if let Some(rule) = ability.spend().and_then(|r| r.rider?.rule()) {
                number_rider(rule, rules)?;
            }
        }
    }
    Ok(mask)
}

/// Numbers the rider of a mana ability's restriction, a rule change the mana starts on the
/// spell it is spent on (see [CR 106.6]): "Some spells or abilities that produce mana ... have an
/// additional effect that affects the spell or ability that mana is spent on". So it is one
/// asked of an object.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
fn number_rider(rider: &'static RuleChange, rules: &mut RuleChanges) -> Result<(), Unchecked> {
    if RuleKind::of(rider)?.of_players() {
        return Err(Unchecked::Rule);
    }
    rules.number(rider)?;
    Ok(())
}

/// Numbers the rule changes `ability` names and gives [`Replaces::PLAYER_RULE_CHANGE`]
/// if it is a static ability's rule for players.
pub(super) fn named_by(ability: &Ability, rules: &mut RuleChanges) -> Result<Replaces, Unchecked> {
    let mut replaces = Replaces::NONE;
    ability.try_for_each_rule(|rule| {
        // What a spell says of its own X is read off the face being cast, and is no rule in force.
        if matches!(rule.what, Governed::SpellXAtMost(_) | Governed::SpellXIs(_))
            && ability.kind() == AbilityKind::Static
            && ability.zones() == vellum_card::ZoneSet::STACK
        {
            return Ok(());
        }
        // The name some spells count a card in a graveyard under is read off that card.
        if matches!(rule.what, Governed::CountedAsNamedBySpell { .. })
            && ability.kind() == AbilityKind::Static
            && ability.zones() == vellum_card::ZoneSet::GRAVEYARD
        {
            return Ok(());
        }
        // So is what the spell can't target as it is cast, which is asked of permanents.
        if let Governed::CantTargetWhenCasting(refused) = rule.what
            && ability.kind() == AbilityKind::Static
            && ability.zones() == vellum_card::ZoneSet::STACK
        {
            return if of_a_permanent(refused) {
                Ok(())
            } else {
                Err(Unchecked::Filter)
            };
        }
        replaces |= number_for(ability, rule, rules)?;
        Ok(())
    })?;
    Ok(replaces)
}

/// Whether `rule` says that the permanents a filter accepts can't be regenerated, as "Creatures dealt
/// damage by this creature this turn can't be regenerated this turn." does. The filter is read of the
/// permanent that says it (the rules' `replacement::destruction`), so only a static ability may.
pub(crate) fn bans_regenerating_a_group(rule: &RuleChange) -> bool {
    matches!(
        rule.what,
        Governed::Regenerate(Objects::All {
            zone: vellum_card::Zone::Battlefield,
            ..
        })
    ) && !rule.what.is_about_what_the_target_damages()
}

/// Whether a resolved effect can start `rule`, about the permanents a filter accepts
/// ([`Governed::started_group`]), and its filter can be read while the effect lasts: one with no
/// value of the object that started it. Creatures that can't block or can't attack may be compared
/// with an amount, which the effect counts as it begins and keeps
/// ([`crate::effects::Continuous::RuleBy`]), or may leave out a target
/// ([`Governed::spared_target`]) or, of attacking, what the instruction before acted on
/// ([`Governed::spares_those`]). Creatures that must attack may be of the creature type chosen
/// as the effect resolved, and creatures that can't block may be of the parity (odd or even)
/// chosen as the effect resolved, which the effect keeps the same way.
fn starts_a_group(rule: &RuleChange) -> bool {
    rule.what.started_group().is_some_and(|filter| {
        of_a_permanent(filter)
            || matches!(rule.what, Governed::MustAttack(_))
                && of_a_permanent_or_the_chosen_type(filter)
            || matches!(rule.what, Governed::Block(_) | Governed::Attack(_))
                && (of_a_permanent_or_an_amount(filter)
                    || of_a_permanent_beside_a_target(filter)
                    || matches!(rule.what, Governed::Attack(_))
                        && of_a_permanent_beside_those(filter)
                    || matches!(rule.what, Governed::Block(_))
                        && of_a_permanent_or_the_chosen_parity(filter))
    })
}

/// Whether a change to what spells cost says all of it by itself, so that a resolved effect may
/// start it: a target, a value chosen or a linked card is read for the permanent that makes the rule. A
/// reduction by an amount is started with the amount as it is then
/// ([`crate::effects::Continuous::RuleBy`]).
fn prices_without_its_maker(rule: &RuleChange) -> bool {
    // The permanents of an affinity are counted for the caster, with no maker to read.
    if let Governed::SpellCosts {
        change: SpellCost::NextAffinity(permanents),
        ..
    } = rule.what
        && !of_a_permanent(*permanents)
    {
        return false;
    }
    of_the_chosen_name(rule)
        || matches!(
            rule.what,
            Governed::SpellCosts {
                spells,
                change: SpellCost::More(_)
                    | SpellCost::Less(_)
                    | SpellCost::LessBy(_)
                    | SpellCost::NextLessBy(_)
                    | SpellCost::NextUndaunted
                    | SpellCost::NextAffinity(_)
                    | SpellCost::AtLeast(_)
                    | SpellCost::LessMana(_)
                    | SpellCost::LessColoredMana(_)
                    | SpellCost::MoreColoredMana(_),
                ..
            } if !spells.reads_spell_targets()
                && !spells.reads_chosen()
                && spells.shares_card_type_with().is_none()
        )
}

/// Whether `rule` lowers the cost of the spells with the card name chosen as an effect resolved,
/// as "Spells with the chosen name cost {1} less to cast this turn." does. The effect keeps the
/// name itself, so it needs no permanent that chose one.
const fn of_the_chosen_name(rule: &RuleChange) -> bool {
    matches!(
        rule.what,
        Governed::SpellCosts {
            spells: Filter::Chosen(vellum_card::ChosenKind::CardName),
            change: SpellCost::Less(_),
            nth: None,
        }
    )
}

/// Whether `rule` takes off the increase in cost of a permission to cast that `ability` gives
/// ([`vellum_card::CastTerms::costs_more_unless`]), or is the affinity of the spell cast under it
/// ([`vellum_card::CastTerms::with_affinity`]).
fn of_a_permitted_spell(ability: &Ability, rule: &RuleChange) -> bool {
    let names = |effect: &vellum_card::Effect| {
        effect.any(&|instruction| {
            (instruction.permitted_terms())
                .and_then(|(_, terms)| terms.of_its_spell())
                .is_some_and(|lowers| std::ptr::eq(lowers, rule))
        })
    };
    if let vellum_card::Behavior::Data(effect) = ability.body() {
        return names(effect);
    }
    (ability.modes()).is_some_and(|modal| modal.modes.iter().any(|mode| names(mode.effect)))
}

/// Whether `rule` stops the abilities of the permanents that have or lack some card types, which are
/// the same ones whoever makes it, so that a resolved effect may start it for a player
/// ([`vellum_card::MANA_ONLY_FROM_LANDS`]).
const fn bans_types_for_everyone(rule: &RuleChange) -> bool {
    matches!(
        (rule.players, rule.what),
        (
            vellum_card::Players::EachPlayer,
            Governed::ActivateAbilities {
                sources: vellum_card::AbilitySources::Matching(
                    Filter::Types(_) | Filter::Not(&Filter::Types(_))
                ),
                mana_abilities: true,
            }
        )
    )
}

/// Whether only a resolved effect says `rule`: a ban on casting or playing the name chosen as it
/// resolved ([`vellum_card::Named::SpellChosen`]) or on its target's names
/// ([`vellum_card::Named::FirstTarget`]), a number of further spells this turn
/// ([`Governed::MoreSpellsThisTurn`]), the opponent whose cards a player may play
/// ([`Governed::PlayFromHandOf`]) or cast from their graveyard
/// ([`Governed::CastOnceFromGraveyardOf`]), the cards its source exiled, played for less mana
/// ([`Governed::PlayExiledWithThisForLess`]), the player who chooses which creatures attack or how they block
/// ([`Governed::ChooseAttackers`], [`Governed::ChooseBlocks`]), how the players vote
/// ([`Governed::ChooseVotes`]), the mana that blocking costs, read as the effect began
/// ([`Governed::BlockCostBy`]), the player whose creatures can't
/// attack some planeswalkers ([`Governed::CantAttackMatchingPlaneswalkers`]), the player whom others can't
/// attack ([`Governed::AttackPlayer`]) or that some creatures can't
/// ([`Governed::AttackPlayersOrPlaneswalkers`]), the permanents a player can't sacrifice, a lower cost for the next spell a player casts
/// ([`SpellCost::is_of_the_next_spell`]), or hexproof ignored for the permanents a filter accepts
/// ([`Governed::IgnoreOpponentHexproofFor`]), which the rules read without a permanent that says it.
const fn of_a_resolved_effect(rule: &RuleChange) -> bool {
    matches!(
        rule.what,
        Governed::CastNamed(vellum_card::Named::SpellChosen | vellum_card::Named::FirstTarget)
            | Governed::PlayLandsNamed(vellum_card::Named::SpellChosen)
            | Governed::MoreSpellsThisTurn(_)
            | Governed::PlayFromHandOf { .. }
            | Governed::CastOnceFromGraveyardOf { .. }
            | Governed::PlayExiledWithThisForLess(_)
            | Governed::PlayOneExiledWithThis
            | Governed::CastOneExiledWithThis(_)
            | Governed::PlayOwnedExiledWithThis
            | Governed::CastOncePerType(_)
            | Governed::IgnoreOpponentHexproofFor(_)
            | Governed::ChooseBlocks(_)
            | Governed::BlocksByRandomPiles
            | Governed::ChooseAttackers(_)
            | Governed::ChooseVotes
            | Governed::BlockCostBy(_)
            | Governed::CantAttackMatchingPlaneswalkers { .. }
            | Governed::AttackPlayer(_)
            | Governed::AttackPlayersOrPlaneswalkers(..)
            | Governed::AttackCostAnywhereBy(_)
            | Governed::BeSacrificed(Objects::Those)
            | Governed::CantBeTargetedByOpponents(Objects::Target(_))
            | Governed::SpellCosts {
                change: SpellCost::NextLessBy(_)
                    | SpellCost::NextUndaunted
                    | SpellCost::NextAffinity(_),
                ..
            }
    )
}

/// Whether `rule` keeps some spells or abilities from targeting the permanents a filter accepts
/// ([`Governed::CantBeTargetedByOpponents`], [`Governed::CantBeTargetedByOpponentsSpells`]). A static ability says it, read for the permanent
/// that has it, and a resolved effect may start it, read for the player who controlled the effect.
const fn shields_a_group(rule: &RuleChange) -> bool {
    matches!(
        rule.what,
        Governed::CantBeTargetedByOpponents(_)
            | Governed::CantBeTargetedByOpponentsSpells { .. }
            | Governed::CantBeTargetedByOnly(..)
            | Governed::CantBeTargetedBySpells { .. }
    ) && rule.what.started_group().is_some()
}

fn number_for(
    ability: &Ability,
    rule: &'static RuleChange,
    rules: &mut RuleChanges,
) -> Result<Replaces, Unchecked> {
    let first = rules.id(rule).is_none();
    let id = rules.number(rule)?;
    let kind = RuleKind::of(rule)?;
    let of_players = kind.of_players();
    let is_static = ability.kind() == AbilityKind::Static;
    // A static ability of the blocker, or of what is attached to it, is still there to read its
    // controller and words from. An effect that has resolved leaves only the rule's number.
    if let Governed::RequireBlock {
        attackers,
        blockers: &Objects::All { filter, .. },
    } = rule.what
        && !(is_static && matches!(attackers, Objects::This | Objects::AttachedTo))
        && reads_block_rule_source(filter)
    {
        return Err(Unchecked::Filter);
    }
    if let Governed::BlocksOnly {
        blockers,
        attackers,
    } = rule.what
        && !(is_static
            && matches!(
                blockers,
                Objects::This
                    | Objects::AttachedTo
                    | Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        ..
                    }
            ))
        // An effect on the creatures it names keeps its controller, whom "creatures you control"
        // reads (the rules' `blocks_only_allows`).
        && !(!is_static
            && !matches!(blockers, Objects::This | Objects::All { .. })
            && matches!(attackers, Filter::Not(Filter::Whose(vellum_card::Players::You))))
        && (reads_block_rule_source(*attackers) || attackers.reads_source_power())
    {
        return Err(Unchecked::Filter);
    }
    match (is_static, of_players) {
        // The declaration of attackers reads this cost of the permanents that say it alone.
        (false, _)
            if matches!(
                rule.what,
                Governed::AttackTaxPerCounter
                    | Governed::WalkerAttackTax(_)
                    | Governed::AttackCostBy(_)
                    | Governed::AttackCostWithPlaneswalkersBy(_)
                    | Governed::AttackerChoosesBlocks
            ) =>
        {
            Err(Unchecked::Rule)
        }
        // A static ability has no spell it triggered on, and keeps no number.
        (true, _)
            if matches!(
                rule.what,
                Governed::CastSpells(filter) if filter.is_mana_value_of_that_spell()
            ) =>
        {
            Err(Unchecked::Rule)
        }
        // A name chosen as an effect resolves, and "the next spell you cast this turn", are for a
        // resolved effect alone, which keeps the name or the amount it began with.
        (true, _) if of_a_resolved_effect(rule) => Err(Unchecked::Rule),
        // "If a triggered ability of that creature triggers": of the permanents an effect names,
        // each with an entry of its own that the rules' `stack::trigger::times` counts.
        _ if matches!(
            rule.what,
            Governed::TriggersAgain {
                sources: TriggerSources::Object(_),
                ..
            }
        ) =>
        {
            if is_static {
                Err(Unchecked::Rule)
            } else {
                Ok(Replaces::NONE)
            }
        }
        // A static ability has no target, and no event names a player for it.
        (true, _)
            if matches!(
                rule.players,
                vellum_card::Players::Target(_)
                    | vellum_card::Players::ThatPlayer
                    | vellum_card::Players::OwnerOf(Objects::Target(_))
                    | vellum_card::Players::ControllerOf(Objects::Target(_))
            ) =>
        {
            Err(Unchecked::Players)
        }
        (true, _) if rule.what.spared_target().is_some() || rule.what.spares_those() => {
            Err(Unchecked::Filter)
        }
        // Only a permanent is attached to a player, attacks one or chose one as it entered, so no
        // emblem and no spell on the stack says what "enchanted player", "defending player" or "the
        // chosen player" does.
        (true, _)
            if matches!(
                rule.players,
                vellum_card::Players::Enchanted
                    | vellum_card::Players::Chosen
                    | vellum_card::Players::DefendingPlayer
            ) && ability.zones() != ZoneSet::BATTLEFIELD =>
        {
            Err(Unchecked::Players)
        }
        // "As long as [this] attacked this turn, you may play ...": kept, as the condition of a
        // rule change asked of a permanent is, for whoever reads the permission.
        (true, true)
            if kind.permits_playing()
                && (ability.condition()).is_some_and(crate::static_ability::reads_as_asked) =>
        {
            rules.keep_condition(id, ability.condition(), first);
            Ok(Replaces::PLAYER_RULE_CHANGE)
        }
        // "This spell costs {3} less to cast if you've sacrificed an artifact this turn.": only the
        // spell with it reads it, as its cost is determined, and asks whatever condition a
        // resolving ability may (the rules' `continuous::spell_cost`). No layer reads it.
        (true, true)
            if matches!(rule.what, Governed::SpellCosts { .. })
                && ability.zones() == ZoneSet::STACK =>
        {
            Ok(Replaces::PLAYER_RULE_CHANGE)
        }
        (true, true)
            if ability
                .condition()
                .is_some_and(|condition| !crate::static_ability::supports_condition(condition)) =>
        {
            Err(Unchecked::Condition)
        }
        // A resolved effect has no permanent whose chosen value it could read, or whose enchanted
        // player, and starts its rule for the players it finds then, not for those who attack later.
        (false, _)
            if (kind.reads_its_maker()
                && kind != RuleKind::CantSearchLibraries
                && !of_a_resolved_effect(rule)
                && !bans_types_for_everyone(rule)
                && !shields_a_group(rule))
                || super::permanents::holds_out_every_permanent(rule)
                // The player the resolution itself chose is one that only a requirement to attack
                // them keeps.
                || matches!(rule.players, vellum_card::Players::Chosen)
                    && !matches!(rule.what, Governed::AttacksPlayerIfAble(_))
                || matches!(
                    rule.players,
                    vellum_card::Players::Enchanted
                        | vellum_card::Players::OpponentsWhoAttackedYou
                        | vellum_card::Players::OpponentsWho(_)
                        | vellum_card::Players::OpponentsControllingMore(_) | vellum_card::Players::ControllingMostPermanents
                )
                // The defending player is settled as the effect begins (see CR 508.5), and a rule
                // about a player by themselves, as playing with their hand revealed is, stays with
                // that player.
                || (matches!(rule.players, vellum_card::Players::DefendingPlayer)
                    && !matches!(rule.what, Governed::Player(_)))
                // The player an instruction before chose is kept only as the one to attack.
                || (matches!(rule.players, vellum_card::Players::Chosen)
                    && !matches!(rule.what, Governed::AttacksPlayerIfAble(_)))
                || matches!(
                    rule.what,
                    Governed::PreventDamageBy { .. }
                        | Governed::DamageSourceIsColorless(_)
                        | Governed::SpellCosts {
                            spells: Filter::Chosen(_),
                            ..
                        }
                ) && !of_the_chosen_name(rule)
                || matches!(
                    rule.what,
                    Governed::CastSpells(filter)
                        if filter.is_of_chosen_mana_value()
                            || filter.is_of_chosen_color()
                            || filter.is_of_chosen_card_type()
                ) =>
        {
            Err(Unchecked::Rule)
        }
        // A requirement to attack some players reads them for the creature's owner, and one to
        // block an attacker names a pair of creatures, which only a resolved effect says. One to
        // attack the player who controls the enchanted creature is a static ability's.
        (true, false)
            if kind != RuleKind::AttacksHostsController
                && !matches!(rule.players, vellum_card::Players::NotedInDraft(_))
                && matches!(
                    rule.what,
                    Governed::AttacksPlayerIfAble(_)
                        | Governed::AttacksPermanentIfAble(..)
                        | Governed::PlayersCreaturesAttackPermanentIfAble(_)
                        | Governed::PlayersCreaturesAttackYouIfAble
                        | Governed::AttackEachOther
                        | Governed::BlocksIfAble { .. }
                ) =>
        {
            Err(Unchecked::Rule)
        }
        // A lock on the permanents it names, and a ban on regenerating one, but not one on a group
        // ([`bans_regenerating_a_group`]), are found by the entries
        // of the effects that started them, and a permission for one cast is an entry that the cast
        // uses up.
        (true, _)
            if matches!(
                kind,
                RuleKind::CantActivateOn
                    | RuleKind::CantBeRegenerated
                    | RuleKind::DamageStaysOn
                    | RuleKind::IgnoresShroud
            ) && !bans_regenerating_a_group(rule)
                || matches!(rule.what, Governed::CastOnceFromGraveyard { .. }) =>
        {
            Err(Unchecked::Rule)
        }
        // The players found with the layers are read for an effect's entries alone, one for each
        // time an effect started the requirements.
        (true, true) if kind == RuleKind::AttacksOthers => Err(Unchecked::Rule),
        // Who goads a creature is read with no scene to find a condition in.
        (true, false) if kind == RuleKind::Goaded && ability.condition().is_some() => {
            Err(Unchecked::Condition)
        }
        // An effect that has resolved keeps no permanent whose name a creature could share.
        (false, _)
            if kind == RuleKind::Goaded
                && (rule.what.group())
                    .is_some_and(|group| group.filter.reads_names_from_source()) =>
        {
            Err(Unchecked::Filter)
        }
        // A static ability's combat rule is found on the creature with it or the one it is
        // attached to, never on a creature another object names. "Can't be blocked by ...",
        // "except by ..." and "by more than ..." may be said of the creatures a filter accepts
        // too ("Creatures you control can't be blocked by Walls."): the declaration of blockers
        // reads the permanents and emblems that say it (the rules' `blocked_by_rules`). So may
        // "Each creature assigns combat damage equal to its toughness rather than its power.",
        // which combat damage reads from the permanents that say it. And so may each rule of a
        // group ([`Governed::group`]), as "Islands don't untap ..." is, and "Permanents can't phase
        // in.", which the untap step reads.
        (true, false)
            if kind.started_on_a_permanent()
                && kind != RuleKind::CantBeTargeted
                && !matches!(rule.what.about(), Some(Objects::This | Objects::AttachedTo))
                && rule.what.group().is_none()
                && !bans_regenerating_a_group(rule)
                && !super::permanents::holds_out_every_permanent(rule)
                && !matches!(
                    rule.what,
                    Governed::BlockedBy {
                        attackers: Objects::All {
                            zone: vellum_card::Zone::Battlefield,
                            ..
                        },
                        ..
                    } | Governed::BlocksOnly {
                        blockers: Objects::All {
                            zone: vellum_card::Zone::Battlefield,
                            ..
                        },
                        ..
                    } | Governed::AttackDespiteDefender(Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        ..
                    }) | Governed::AttackAsThoughHasty {
                        creatures: Objects::All {
                            zone: vellum_card::Zone::Battlefield,
                            ..
                        },
                        ..
                    } | Governed::AssignsCombatDamage {
                        creatures: Objects::All {
                            zone: vellum_card::Zone::Battlefield,
                            ..
                        },
                        ..
                    }
                ) =>
        {
            Err(Unchecked::Rule)
        }
        (true, true) => {
            if kind.costs_in_combat()
                || matches!(
                    rule.what,
                    Governed::PreventDamageBy { .. } | Governed::DamageSourceIsColorless(_)
                )
            {
                rules.keep_condition(id, ability.condition(), first);
            }
            Ok(Replaces::PLAYER_RULE_CHANGE)
        }
        // Asked of the permanent, with its condition, as the rule is applied.
        (true, false) => {
            rules.keep_condition(id, ability.condition(), first);
            Ok(Replaces::NONE)
        }
        // Started by the ability's effect, on the players it names as it resolves.
        (false, true) => Ok(Replaces::NONE),
        // "Creatures you control can't be blocked this turn.": started on the player whose spell or
        // ability says it, and read of the permanents its filter accepts from then on (the rules'
        // `rule_change::groups`). "All other artifacts ... don't untap" is started on each that
        // the effect finds, which no combat rule may be: it affects those that arrive later too
        // (see CR 611.2c).
        (false, false) if let Some(group) = rule.what.group() => {
            let on_each = group.other && kind == RuleKind::StaysTapped;
            if on_each || starts_a_group(rule) {
                Ok(Replaces::NONE)
            } else {
                Err(Unchecked::Rule)
            }
        }
        // Started by the ability's effect, as an Effects entry on each creature it is about,
        // which the combat declarations find (the rules' `combat_rules_on`).
        (false, false) if matches!(kind, RuleKind::CantAttack) => {
            if matches!(
                rule.what,
                Governed::Attack(
                    Objects::This | Objects::Target(_) | Objects::Those | Objects::TriggeredOn
                ) | Governed::AttackOrBlock(Objects::Target(_))
                    | Governed::OnlyTheseAttack(Objects::Those)
            ) {
                Ok(Replaces::NONE)
            } else {
                Err(Unchecked::Rule)
            }
        }
        // "Each of those creatures can't attack you or planeswalkers you control for as long as it
        // has a vow counter on it": the declaration of attackers reads the player the entry keeps.
        // Or "creatures they control can't attack you this turn", which that player keeps, as they do
        // "you can't attack that player this turn" and the nearest opponent they may attack.
        (false, false) if matches!(kind, RuleKind::CantAttackYou) => {
            if matches!(
                rule.what,
                Governed::AttackPlayer(_)
                    | Governed::AttackPlayersOrPlaneswalkers(..)
                    | Governed::AttackNearest(_)
                    | Governed::AttackYouOrYourPermanents(_)
            ) || matches!(rule.what, Governed::AttackYouOrYourPlaneswalkers(objects)
                if objects != Objects::AttachedTo)
                || matches!(
                    (rule.what, rule.players),
                    (
                        // "Creatures they control can't attack you", and "you can't be attacked
                        // except by ...", started on the player protected.
                        Governed::AttackYou(Objects::All { .. }),
                        vellum_card::Players::ThatPlayer | vellum_card::Players::You
                    )
                )
            {
                if matches!(rule.what, Governed::AttackYou(_))
                    && matches!(rule.players, vellum_card::Players::You)
                {
                    rules.keep_shelter(id);
                }
                Ok(Replaces::NONE)
            } else {
                Err(Unchecked::Rule)
            }
        }
        // "You can't sacrifice those creatures this turn.": an entry on each, with who can't. Or "it
        // can't be sacrificed this turn", of the ability's own source: an entry that stops whoever
        // controls it.
        (false, false)
            if matches!(
                rule.what,
                Governed::BeSacrificed(Objects::This | Objects::Those)
            ) =>
        {
            Ok(Replaces::NONE)
        }
        // "Target creature can't block this turn.", "this creature can't block this combat.",
        // "enchanted creature can't block this turn.": of the creature the effect targeted or acted
        // on, of the ability's own source, or of what that is attached to as the effect begins,
        // whatever becomes of either later.
        (false, false) if matches!(kind, RuleKind::CantBlock) => {
            if matches!(
                rule.what,
                Governed::Block(
                    Objects::This
                        | Objects::AttachedTo
                        | Objects::Target(_)
                        | Objects::Those
                        | Objects::ExceptThose(Objects::Target(_))
                ) | Governed::OnlyTheseBlock(Objects::Those)
            ) {
                Ok(Replaces::NONE)
            } else {
                Err(Unchecked::Rule)
            }
        }
        // Read of the permanents that say it, which a resolved effect is none of.
        (false, false) if bans_regenerating_a_group(rule) => Err(Unchecked::Rule),
        // "Only land creatures can attack during that combat phase": a restriction that comes with
        // a phase the ability adds, which the declaration of attackers reads for that phase.
        (false, false) if kind.started_on_a_permanent() => Ok(Replaces::NONE),
        // "Players can't search libraries this turn.": started on the players it names, for whom a
        // search asks it beside what the permanents say (the rules' `library_search`).
        (false, false) if kind == RuleKind::CantSearchLibraries => Ok(Replaces::NONE),
        // "Face-down spells you cast this turn cost {1} less to cast.": started on the players it
        // names, as an Effects entry each, which the rules' `spell_cost` adds up.
        (false, false) if kind == RuleKind::SpellCost && prices_without_its_maker(rule) => {
            Ok(Replaces::NONE)
        }
        // "Until end of turn, you may play cards exiled with [this].": started on the player with the
        // source beside it, whose cards the rules' `casting::exiled` finds.
        (false, false)
            if matches!(
                rule.what,
                Governed::PlayExiledWithThisForLess(_)
                    | Governed::PlayOneExiledWithThis
                    | Governed::CastOneExiledWithThis(_)
                    | Governed::PlayOwnedExiledWithThis
                    | Governed::CastOncePerType(_)
            ) =>
        {
            Ok(Replaces::NONE)
        }
        // "If that spell doesn't target a creature you control, it costs {8} more to cast this
        // way.": started on nobody. Only the spell cast under the permission reads it, as its
        // total cost is found (the rules' `spell_cost::own`).
        (false, false) if of_a_permitted_spell(ability, rule) => Ok(Replaces::NONE),
        // "The next spell you cast this turn can't be countered": started on that spell as it
        // becomes cast (the rules' `interpret::protect_next_spell`). "Target spell can't be
        // countered": started on that spell at once.
        (false, false) if std::ptr::eq(rule, &raw const CANT_BE_COUNTERED) => Ok(Replaces::NONE),
        (false, false) => Err(Unchecked::Rule),
    }
}
