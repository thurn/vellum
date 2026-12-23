//! [`super::RuleChange::words`]'s phrases for the kinds of rule a card may change.

use super::{Assigns, BlockedBy, Governed, PlayerRules, SpellCost};
use crate::characteristics::Types;
use crate::filter::Filter;
use crate::mana::ManaColor;

pub(super) fn cost_words(spells: &str, change: SpellCost) -> String {
    match change {
        SpellCost::More(n) => format!("paying {n} more for {spells}"),
        SpellCost::Less(n) => format!("paying {n} less for {spells}"),
        SpellCost::MoreBy(_) => format!("paying more for {spells} by a count"),
        SpellCost::LessBy(_) => format!("paying less for {spells} by a count"),
        SpellCost::LessMana(_) => format!("paying less mana for {spells}"),
        SpellCost::AtLeast(n) => format!("paying at least {n} for {spells}"),
        SpellCost::PerExtraTarget(_) => format!("paying more for {spells} for each extra target"),
    }
}

/// Spells cast for an alternative cost, perhaps only the `nth` each turn or on the caster's turn.
pub(super) fn alternative_cost_words(spells: &str, nth: Option<u8>, own_turn: bool) -> String {
    let mut words = format!("casting {spells} for an alternative cost");
    if let Some(n) = nth {
        words = format!("{words}, for number {n} of them each turn");
    }
    if own_turn {
        words.push_str(", on their own turn");
    }
    words
}

/// [`RuleChange::words`] of the rules that apply to the player directly.
pub(super) fn player_words(changes: PlayerRules) -> String {
    if changes == PlayerRules::ONE_DRAW_EACH_TURN {
        return "unable to draw more than one card each turn".to_owned();
    }
    let mut rules = Vec::new();
    for (rule, words) in [
        (PlayerRules::NO_MAXIMUM_HAND_SIZE, "no maximum hand size"),
        (
            PlayerRules::ONE_DRAW_EACH_TURN,
            "a limit of one draw each turn",
        ),
        (
            PlayerRules::LIFE_CANT_CHANGE,
            "a life total that can't change",
        ),
        (
            PlayerRules::PROTECTION_FROM_EVERYTHING,
            "protection from everything",
        ),
        (
            PlayerRules::PROTECTION_FROM_OPPONENTS,
            "protection from each of their opponents",
        ),
        (PlayerRules::HEXPROOF, "hexproof"),
        (PlayerRules::SHROUD, "shroud"),
        (
            PlayerRules::CANT_LOSE_GAME,
            "a prohibition on losing the game",
        ),
        (
            PlayerRules::CANT_WIN_GAME,
            "a prohibition on winning the game",
        ),
    ] {
        if changes.contains(rule) {
            rules.push(words.to_owned());
        }
    }
    let colors = changes.hexproof_colors();
    if !colors.is_empty() {
        rules.push(crate::render::words::hexproof_from(colors));
    }
    for color in ManaColor::ALL {
        let kind = crate::render::words::mana_color(color);
        if changes.contains(PlayerRules::keeps_unspent_mana(color)) {
            rules.push(format!("unspent {kind} mana that isn't lost"));
        }
        if changes.contains(PlayerRules::unspent_mana_becomes(color)) {
            rules.push(format!(
                "unspent mana that becomes {kind} instead of being lost"
            ));
        }
    }
    if rules.is_empty() {
        "with no change to themselves".to_owned()
    } else {
        format!("with {}", crate::render::words::list(&rules, "and"))
    }
}

/// [`RuleChange::words`] of a combat requirement, restriction or cost to attack.
pub(super) fn combat_words(what: Governed) -> String {
    match what {
        Governed::MustBlock(_) => {
            "with creatures that all creatures able to block must block".to_owned()
        }
        Governed::MustBeBlocked(_) => "with creatures that must be blocked if able".to_owned(),
        Governed::BeBlocked(_) => "with creatures that can't be blocked".to_owned(),
        // The words of "except by N or more" and "greater power" are those saves hold from
        // before the general entry, so they stay as they were.
        Governed::BlockedBy { by, .. } => match by {
            BlockedBy::GreaterPower => {
                "with creatures that creatures with greater power can't block".to_owned()
            }
            BlockedBy::AtLeast(n) => {
                format!("with creatures that can't be blocked by fewer than {n} creatures")
            }
            BlockedBy::AtMost(n) => {
                format!("with creatures that can't be blocked by more than {n} creatures")
            }
            BlockedBy::Matching(_) => "with creatures that some creatures can't block".to_owned(),
            BlockedBy::OnlyMatching(_) => {
                "with creatures that only some creatures can block".to_owned()
            }
        },
        Governed::BlocksOnly { .. } => {
            "with creatures restricted in what they can block".to_owned()
        }
        Governed::BlocksIfAble { .. } => {
            "with creatures that block a given attacker if able".to_owned()
        }
        Governed::AttackDespiteDefender(_) => {
            "with creatures that can attack as though they didn't have defender".to_owned()
        }
        Governed::AssignsCombatDamage { by, .. } => match by {
            Assigns::Toughness => {
                "with creatures that assign combat damage equal to their toughness".to_owned()
            }
            Assigns::Nothing => "with creatures that assign no combat damage".to_owned(),
            Assigns::AsThoughUnblocked => {
                "with creatures that may assign combat damage as though unblocked".to_owned()
            }
        },
        Governed::MustAttack(_) => "with creatures that attack each combat if able".to_owned(),
        Governed::AttacksOthersIfAble(_) => {
            "whom creatures attack another player rather than, each combat if able".to_owned()
        }
        Governed::AttacksPlayerIfAble(_) => {
            "with creatures that attack a player this turn if able".to_owned()
        }
        Governed::Goaded => "with goaded creatures".to_owned(),
        Governed::Alone { .. } => "with creatures that can't attack or block alone".to_owned(),
        Governed::CombatLimit {
            attackers,
            blockers,
        } => {
            let limit = |n: Option<u8>, verb| n.map(|n| format!("at most {n} {verb}")).into_iter();
            let limits: Vec<String> = limit(attackers, "attacking")
                .chain(limit(blockers, "blocking"))
                .collect();
            format!("with {} creatures each combat", limits.join(" and "))
        }
        Governed::AttackCost(cost) => {
            format!("attacked only by creatures whose controller pays {cost:?} for each")
        }
        Governed::CastSpells(_)
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
        | Governed::CastFromZone { .. }
        | Governed::EnterFromZone { .. }
        | Governed::TakeStep(_)
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::Block(_)
        | Governed::UntapInUntapStep(_)
        | Governed::BlockAnyNumber(_)
        | Governed::Attack { .. }
        | Governed::AttackOrBlock(_)
        | Governed::ActivateAbilities { .. }
        | Governed::Counter(_)
        | Governed::CounterAny
        | Governed::PreventDamage { .. }
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AlternativeCost { .. }
        | Governed::GrantWarp { .. }
        | Governed::KeyedCost { .. }
        | Governed::Player(_)
        | Governed::MaximumHandSize(_)
        | Governed::ExtraLandPlays(_)
        | Governed::PlayLandsFrom(_)
        | Governed::UntapDuringUntapStepOf { .. }
        | Governed::TriggersAgain { .. }
        | Governed::CastExiledWithThis { .. }
        | Governed::CastFromLibraryTop { .. }
        | Governed::CastFromGraveyard { .. }
        | Governed::SpendAsAnyColor(_)
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::StationsWith { .. } => unreachable!("a combat rule"),
    }
}

/// The spells a filter accepts, in a word or two.
pub(super) fn spells(filter: Filter) -> &'static str {
    match filter {
        Filter::Any => "spells",
        Filter::Types(types) if types == Types::SORCERY => "sorceries",
        Filter::Types(types) if types == Types::INSTANT => "instants",
        Filter::Types(types) if types == Types::CREATURE => "creature spells",
        Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Tapped
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::Warped
        | Filter::Renowned
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::CrewedByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::Targets { .. }
        | Filter::SharesCreatureTypeWithThis
        | Filter::GreatestOfController(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Not(_)
        | Filter::All(_)
        | Filter::AnyOf(_)
        | Filter::InZone(_) => "some spells",
    }
}

/// "Able to cast [spells] from the top of their library", which may cost life instead of mana.
pub(super) fn library_top_words(filter: Filter, pay_life: bool) -> String {
    let price = if pay_life {
        " for life equal to their mana values"
    } else {
        ""
    };
    format!(
        "able to cast {} from the top of their library{price}",
        spells(filter)
    )
}
