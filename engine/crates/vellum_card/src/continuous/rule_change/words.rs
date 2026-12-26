//! [`super::RuleChange::words`]'s phrases for the kinds of rule a card may change.

use super::{
    Assigns, BlockedBy, CrewPower, EquipRule, Governed, HandSize, PermanentRule, PlayerRules,
    RuleChange, SpellCost, When,
};
use crate::characteristics::{Keywords, Types};
use crate::filter::Filter;
use crate::mana::ManaColor;

pub(super) fn cost_words(spells: &str, change: SpellCost) -> String {
    match change {
        SpellCost::More(n) => format!("paying {n} more for {spells}"),
        SpellCost::Less(n) => format!("paying {n} less for {spells}"),
        SpellCost::MoreBy(_) => format!("paying more for {spells} by a count"),
        SpellCost::LessBy(_) => format!("paying less for {spells} by a count"),
        SpellCost::NextLessBy(_) => format!("paying less for the next of {spells} by a count"),
        SpellCost::LessMana(_) | SpellCost::LessColoredMana(_) | SpellCost::LessManaForEach(_) => {
            format!("paying less mana for {spells}")
        }
        SpellCost::AtLeast(n) => format!("paying at least {n} for {spells}"),
        SpellCost::PerExtraTarget(_) => format!("paying more for {spells} for each extra target"),
        SpellCost::Life(n) => format!("paying {n} more life for {spells}"),
        SpellCost::LessPerTarget(n) => format!("paying {n} less for {spells} for each target"),
        SpellCost::MorePerTarget(n) => format!("paying {n} more for {spells} for each target"),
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
        (
            PlayerRules::ACTIVATE_EXHAUST_AGAIN,
            "leave to activate exhaust abilities again",
        ),
        (
            PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN,
            "leave to look at opponents' face-down creatures",
        ),
        (PlayerRules::HEXPROOF, "hexproof"),
        (PlayerRules::SHROUD, "shroud"),
        (
            PlayerRules::CANT_LOSE_GAME,
            "a prohibition on losing the game",
        ),
        (
            PlayerRules::DONT_LOSE_AT_ZERO_LIFE,
            "no loss of the game for having 0 or less life",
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
        rules.push(crate::naming::hexproof_from(colors));
    }
    for color in ManaColor::ALL {
        let kind = crate::naming::mana_color(color);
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
        format!("with {}", crate::naming::list(&rules, "and"))
    }
}

/// [`RuleChange::words`] of [`Governed::BlockedBy`]. The words of "except by N or more" and
/// "greater power" are those saves hold from before the general entry, so they stay as they were.
fn blocked_by_words(by: BlockedBy) -> String {
    match by {
        BlockedBy::GreaterPower => {
            "with creatures that creatures with greater power can't block".to_owned()
        }
        BlockedBy::LesserPower => {
            "with creatures that creatures with less power can't block".to_owned()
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
        BlockedBy::DefendingPlayerControls(_) => {
            "with creatures that can't be blocked while defending players control something"
                .to_owned()
        }
    }
}

/// [`RuleChange::words`] of a rule about how creatures assign their combat damage.
const fn assigns_words(by: Assigns) -> &'static str {
    match by {
        Assigns::Toughness => "with creatures that assign combat damage equal to their toughness",
        Assigns::Nothing => "with creatures that assign no combat damage",
        Assigns::AsThoughUnblocked => {
            "with creatures that may assign combat damage as though unblocked"
        }
    }
}

/// [`RuleChange::words`] of a combat requirement, restriction or cost to attack.
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, an arm per rule change"
)]
pub(super) fn combat_words(what: Governed) -> String {
    match what {
        Governed::MustBlock(_) => {
            "with creatures that all creatures able to block must block".to_owned()
        }
        Governed::MustBeBlocked(_) => "with creatures that must be blocked if able".to_owned(),
        Governed::BeBlocked(_) => "with creatures that can't be blocked".to_owned(),
        Governed::BlockedBy { by, .. } => blocked_by_words(by),
        Governed::BlocksOnly { .. } => {
            "with creatures restricted in what they can block".to_owned()
        }
        Governed::BlocksIfAble { .. } => {
            "with creatures that block a given attacker if able".to_owned()
        }
        Governed::AttackDespiteDefender(_) => {
            "with creatures that can attack as though they didn't have defender".to_owned()
        }
        Governed::AssignsCombatDamage { by, .. } => assigns_words(by).to_owned(),
        Governed::MustAttack(_) => "with creatures that attack each combat if able".to_owned(),
        Governed::BlocksAnyIfAble(_) => "with creatures that block if able".to_owned(),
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
        Governed::AttackCostWithPlaneswalkers(cost) => format!(
            "attacked, with their planeswalkers, only by creatures whose controller pays {cost:?} \
             for each"
        ),
        Governed::BlockCost(cost) => {
            format!("with creatures that block only if their controller pays {cost:?} for each")
        }
        Governed::CastSpells(_)
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::EnterFromZone { .. }
        | Governed::TakeStep(_)
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::Block(_)
        | Governed::UntapInUntapStep(_)
        | Governed::BlockAnyNumber(_)
        | Governed::Attack(_)
        | Governed::AttackOrBlock(_)
        | Governed::AttackYouOrYourPlaneswalkers(_)
        | Governed::AttackItsOwner(_)
        | Governed::ActivateAbilities { .. }
        | Governed::ActivateAbilitiesOf(_)
        | Governed::Counter(_)
        | Governed::CounterAny
        | Governed::DrawDuringDrawStepOf(_)
        | Governed::TargetGraveyardCards
        | Governed::PreventDamage { .. }
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AbilityCostsBy { .. }
        | Governed::UnlockCosts(_)
        | Governed::AlternativeCost { .. }
        | Governed::GrantWarp { .. }
        | Governed::CastFreeOnceEachTurn { .. }
        | Governed::CollectEvidenceInstead { .. }
        | Governed::KeyedCost { .. }
        | Governed::GrantPayment { .. }
        | Governed::LifeForMana(_)
        | Governed::LifeForLess { .. }
        | Governed::PayLifeToCastOrActivate
        | Governed::ManaAbilitiesCostLife { .. }
        | Governed::GrantEmerge { .. }
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
        | Governed::MaximumHandSize(_)
        | Governed::ExtraLandPlays(_)
        | Governed::PayLifeFromLibrary
        | Governed::PlayLandsFrom(_)
        | Governed::PlayMatchingLandsFrom { .. }
        | Governed::UntapDuringUntapStepOf { .. }
        | Governed::TriggersAgain { .. }
        | Governed::EnteringCausesNoTriggers(_)
        | Governed::EnteringCausesNoTriggersOf { .. }
        | Governed::OfPermanents { .. }
        | Governed::GetCounters(_)
        | Governed::VentureCap(_)
        | Governed::CastExiledWithThis { .. }
        | Governed::CastOwnedExiledWithThis { .. }
        | Governed::PlayExiledFreeOnceOnYourTurn
        | Governed::CastFromLibraryTop { .. }
        | Governed::CastFromLibraryTopOnceEachTurn { .. }
        | Governed::CastFromLibraryTopWithParts { .. }
        | Governed::PlotFromLibraryTop
        | Governed::CastFromGraveyard { .. }
        | Governed::CastOnceFromGraveyard { .. }
        | Governed::CastFromAnyGraveyard { .. }
        | Governed::PlayFromExile { .. }
        | Governed::CastFromExile { .. }
        | Governed::PlayFromExileOnceEachTurn { .. }
        | Governed::SpendAnyTypeToCast(_)
        | Governed::SpendAnyTypeToActivate(_)
        | Governed::Equip(_)
        | Governed::SpendAsAnyColorToCast(_)
        | Governed::SpendAsAnyColor(_)
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::BeSacrificed(_)
        | Governed::CantPhaseIn(_)
        | Governed::BecomeSuspected(_)
        | Governed::Crew(_)
        | Governed::SpellXAtMost(_)
        | Governed::CantTargetWhenCasting(_)
        | Governed::UmbraArmor(_)
        | Governed::UntapAtMost { .. }
        | Governed::TurnFaceUp(_)
        | Governed::IgnoreHexproof(_)
        | Governed::TriggerWard(_)
        | Governed::BeAttackedWithPlaneswalkers
        | Governed::BeAttacked(_)
        | Governed::StationsWith { .. }
        | Governed::CrewsWith { .. } => unreachable!("a combat rule"),
    }
}

/// The spells a filter accepts, in a word or two.
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, a line per filter"
)]
pub(super) fn spells(filter: Filter) -> &'static str {
    if filter.is_mana_value_of_that_spell() {
        return "spells with the same mana value as an earlier spell";
    }
    match filter {
        Filter::Any => "spells",
        Filter::Types(types) if types == Types::SORCERY => "sorceries",
        Filter::Types(types) if types == Types::INSTANT => "instants",
        Filter::Types(types) if types == Types::CREATURE => "creature spells",
        Filter::FaceDown => "face-down spells",
        Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Tapped
        | Filter::Token
        | Filter::Nameless
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasDisturb
        | Filter::HasUnearth
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Transformed
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Targets { .. }
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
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

impl RuleChange {
    /// The rule can change which X values are legal by capping the spell's mana value.
    pub fn limits_cast_mana_value(&self) -> bool {
        self.when == When::Never
            && matches!(self.what, Governed::CastSpells(filter) if filter.has_cast_mana_value_limit())
    }

    /// The change in words, said of who it applies to, as in "player 1 casting sorceries
    /// as though they had flash": how a description of a game names it, as a save's record
    /// of what a checkpoint would lose does.
    #[allow(clippy::too_many_lines)] // One arm per rule a card may change.
    pub fn words(&self) -> String {
        match (self.what, self.when) {
            (
                Governed::SpellCap {
                    spells: filter,
                    limit,
                },
                _,
            ) => {
                format!("casting at most {limit} {} each turn", spells(filter))
            }
            (Governed::VentureCap(1), _) => {
                "venturing into the dungeon at most once each turn".to_owned()
            }
            (Governed::VentureCap(limit), _) => {
                format!("venturing into the dungeon at most {limit} times each turn")
            }
            (Governed::CastSpells(filter), When::OnlyAsSorcery) => {
                format!(
                    "casting {} only when they could cast a sorcery",
                    spells(filter)
                )
            }
            (Governed::CastSpells(filter), When::AsInstant) => {
                format!("casting {} as though they had flash", spells(filter))
            }
            (Governed::ActivateLoyaltyAbilities(_), When::OnlyAsSorcery) => {
                "with loyalty abilities to activate only as a sorcery".to_owned()
            }
            (Governed::ActivateLoyaltyAbilities(_), When::AsInstant) => {
                "with loyalty abilities to activate at instant speed".to_owned()
            }
            (Governed::CastSpells(filter), When::Never) => {
                format!("unable to cast {}", spells(filter))
            }
            (Governed::ActivateLoyaltyAbilities(_), When::Never) => {
                "with loyalty abilities that can't be activated".to_owned()
            }
            (Governed::UntapInUntapStep(_), When::Optionally) => {
                "with permanents they may choose not to untap during their untap step".to_owned()
            }
            (Governed::UntapInUntapStep(_), _) => {
                "with permanents that don't untap during their untap step".to_owned()
            }
            (Governed::LegendRule(_), _) => {
                "with permanents that the legend rule doesn't apply to".to_owned()
            }
            (Governed::CantPhaseIn(_), _) => "with permanents that can't phase in".to_owned(),
            (Governed::BeSacrificed(_), _) => "with permanents that can't be sacrificed".to_owned(),
            (Governed::BecomeSuspected(_), _) => {
                "with creatures that can't become suspected".to_owned()
            }
            (Governed::Crew(_), _) => "with creatures that can't crew Vehicles".to_owned(),
            (Governed::UmbraArmor(_), _) => "with Auras that have umbra armor".to_owned(),
            (Governed::UntapAtMost { limit, .. }, _) => {
                format!("untapping at most {limit} of some permanents during their untap step")
            }
            (Governed::TurnFaceUp(_), _) => {
                "with permanents that can't be turned face up".to_owned()
            }
            (Governed::IgnoreHexproof(_), _) => {
                "with creatures whose hexproof doesn't stop them".to_owned()
            }
            (Governed::TriggerWard(_), _) => {
                "with creatures whose ward abilities don't trigger".to_owned()
            }
            (Governed::BeAttacked(_), _) => "with planeswalkers that can't be attacked".to_owned(),
            (Governed::BeAttackedWithPlaneswalkers, _) => {
                "without being attacked, nor their planeswalkers".to_owned()
            }
            (Governed::SpellXAtMost(_), _) => "with spells whose X is limited".to_owned(),
            (Governed::CantTargetWhenCasting(_), _) => {
                "with a spell whose targets are limited as it is cast".to_owned()
            }
            (Governed::RemoveDamageInCleanup(_), _) => {
                "with permanents that keep their damage in cleanup steps".to_owned()
            }
            (Governed::StationsWith { .. }, _) => {
                "with creatures that station permanents using their toughness".to_owned()
            }
            (Governed::CrewsWith { by, .. }, _) => match by {
                CrewPower::Plus(n) => format!(
                    "with creatures that saddle and crew as though their power were {n} greater"
                ),
                CrewPower::Toughness => {
                    "with creatures that saddle and crew using their toughness".to_owned()
                }
            },
            (Governed::BlockAnyNumber(_), _) => {
                "with creatures that can block any number of creatures".to_owned()
            }
            (Governed::Block(_), When::Never) => "with creatures that can't block".to_owned(),
            (Governed::Block(_), When::OnlyAsSorcery | When::AsInstant) => {
                "with creatures that block at a changed time".to_owned()
            }
            (Governed::Attack(_), When::Never) => {
                "with creatures that can't attack, or only some players".to_owned()
            }
            (
                Governed::AttackYouOrYourPlaneswalkers(_) | Governed::AttackItsOwner(_),
                When::Never,
            ) => "with creatures that can't attack some players".to_owned(),
            (
                Governed::AttackYouOrYourPlaneswalkers(_) | Governed::AttackItsOwner(_),
                When::OnlyAsSorcery | When::AsInstant,
            ) => "with creatures that attack some players at a changed time".to_owned(),
            (Governed::AttackOrBlock(_), When::Never) => {
                "with creatures that can't attack or block".to_owned()
            }
            (Governed::AttackOrBlock(_), When::OnlyAsSorcery | When::AsInstant) => {
                "with creatures that attack and block at a changed time".to_owned()
            }
            (Governed::Attack(_), When::OnlyAsSorcery | When::AsInstant) => {
                "with creatures that attack at a changed time".to_owned()
            }
            (Governed::ActivateAbilities { sources, .. }, When::Never) => {
                format!("unable to activate the abilities of {}", sources.words())
            }
            (Governed::ActivateAbilitiesOf(_), _) => {
                "with permanents whose abilities can't be activated".to_owned()
            }
            (Governed::ActivateAbilities { .. }, When::OnlyAsSorcery | When::AsInstant) => {
                "with abilities of named sources to activate at a changed time".to_owned()
            }
            (Governed::CastFromZone { spells: filter, .. }, _) => {
                format!("unable to cast {} from certain zones", spells(filter))
            }
            (Governed::PlayFromZone { .. }, _) => {
                "unable to play cards from certain zones".to_owned()
            }
            (Governed::EnterFromZone { .. }, _) => {
                "with cards that can't enter the battlefield from certain zones".to_owned()
            }
            (Governed::CastNamed(_), When::Never | When::OnlyAsSorcery | When::AsInstant) => {
                "restricted in casting spells with a chosen name".to_owned()
            }
            (Governed::Counter(_), When::Never) => {
                "with a spell that can't be countered".to_owned()
            }
            (Governed::Counter(_), When::OnlyAsSorcery | When::AsInstant) => {
                "with a spell countered at a changed time".to_owned()
            }
            (
                Governed::SpellCosts {
                    spells: filter,
                    change,
                    nth,
                },
                _,
            ) => {
                let paid = cost_words(spells(filter), change);
                nth.map_or(paid.clone(), |n| {
                    format!("{paid}, for number {n} of them each turn")
                })
            }
            (Governed::AbilityCosts(cost), _) if cost.more > 0 => format!(
                "paying {} more to activate the abilities of {}",
                cost.more,
                cost.sources.words()
            ),
            (Governed::AbilityCosts(cost), _) => format!(
                "paying {} less to activate the abilities of {}",
                cost.less,
                cost.sources.words()
            ),
            (Governed::AbilityCostsBy { cost, .. }, _) => format!(
                "paying less to activate the abilities of {} by a count",
                cost.sources.words()
            ),
            (Governed::UnlockCosts(SpellCost::More(n)), _) => {
                format!("paying {n} more to unlock doors")
            }
            (Governed::UnlockCosts(SpellCost::Less(n)), _) => {
                format!("paying {n} less to unlock doors")
            }
            (Governed::UnlockCosts(_), _) => "paying another amount to unlock doors".to_owned(),
            (
                Governed::AlternativeCost {
                    spells: filter,
                    cost,
                    nth,
                    own_turn,
                    once_each_turn,
                    ..
                },
                _,
            ) => {
                let words = alternative_cost_words(spells(filter), nth, own_turn);
                let price = cost.map_or(String::new(), |cost| format!(" of {cost:?}"));
                let once = if once_each_turn {
                    ", once each turn"
                } else {
                    ""
                };
                format!("{words}{price}{once}")
            }
            (
                Governed::KeyedCost {
                    spells: filter,
                    keyword,
                    ..
                },
                _,
            ) => {
                let keyword = keyword.words().0.to_lowercase();
                format!("casting {} with {keyword}", spells(filter))
            }
            (
                Governed::GrantPayment {
                    spells: filter,
                    keyword,
                },
                _,
            ) => {
                let keyword = payment_keyword(keyword);
                format!("casting {} with {keyword}", spells(filter))
            }
            (Governed::LifeForMana(color), _) => {
                format!("paying 2 life for each {color:?} mana symbol in a cost")
            }
            (
                Governed::LifeForLess {
                    spells: filter,
                    color,
                },
                _,
            ) => {
                format!(
                    "paying 2 life to cast {} for less {color:?} mana",
                    spells(filter)
                )
            }
            (Governed::PayLifeToCastOrActivate, _) => {
                "paying life to cast spells or activate abilities".to_owned()
            }
            (Governed::ManaAbilitiesCostLife { life, .. }, _) => {
                format!("with mana abilities that cost {life} more life")
            }
            (Governed::LoyaltyCosts(added), _) => {
                format!("with loyalty abilities that cost {added:+} more loyalty")
            }
            (Governed::GrantEmerge { spells: filter }, _) => {
                format!("casting {} with emerge", spells(filter))
            }
            (Governed::CounterAny, _) => {
                "with spells and abilities that can't be countered".to_owned()
            }
            (Governed::PreventDamage { combat_only }, _) => {
                let combat = if combat_only { "combat " } else { "" };
                format!("unable to prevent {combat}damage")
            }
            (Governed::GrantWarp { cards, .. }, _) => {
                format!("casting {} from their hand with warp", spells(cards))
            }
            (Governed::CastFreeOnceEachTurn { spells: filter, .. }, _) => {
                format!(
                    "casting {} without paying, once on each of their turns",
                    spells(filter)
                )
            }
            (Governed::CollectEvidenceInstead { spells: filter, .. }, _) => {
                format!("casting {} by collecting evidence", spells(filter))
            }
            (Governed::Player(changes), _) => player_words(changes),
            (Governed::PlayerProtection(_), _) => "protection from a quality".to_owned(),
            (Governed::MaximumHandSize(HandSize::Set(n)), _) => {
                format!("with a maximum hand size of {n}")
            }
            (Governed::MaximumHandSize(HandSize::Plus(n)), _) => {
                format!("with a maximum hand size adjusted by {n:+}")
            }
            (Governed::MaximumHandSize(HandSize::SevenMinus(_)), _) => {
                "with a maximum hand size of seven minus a count".to_owned()
            }
            (
                what @ (Governed::MustBlock(_)
                | Governed::MustBeBlocked(_)
                | Governed::BeBlocked(_)
                | Governed::BlockedBy { .. }
                | Governed::BlocksOnly { .. }
                | Governed::BlocksIfAble { .. }
                | Governed::AttackDespiteDefender(_)
                | Governed::AssignsCombatDamage { .. }
                | Governed::MustAttack(_)
                | Governed::BlocksAnyIfAble(_)
                | Governed::AttacksPlayerIfAble(_)
                | Governed::AttacksOthersIfAble(_)
                | Governed::Goaded
                | Governed::Alone { .. }
                | Governed::CombatLimit { .. }
                | Governed::AttackCost(_)
                | Governed::AttackCostWithPlaneswalkers(_)
                | Governed::BlockCost(_)),
                _,
            ) => combat_words(what),
            (Governed::TakeStep(step), When::Never) => format!("skipping their {step:?} steps"),
            (Governed::TakeStep(step), When::OnlyAsSorcery | When::AsInstant) => {
                format!("taking their {step:?} steps at a changed time")
            }
            (Governed::ExtraLandPlays(n), _) => {
                format!("able to play {n} additional lands each turn")
            }
            (Governed::PayLifeFromLibrary, _) => {
                "exiling cards from the top of their library instead of paying life".to_owned()
            }
            (Governed::PlayLandsFrom(zone), _) => {
                format!("able to play lands from their {zone:?}")
            }
            (Governed::PlayMatchingLandsFrom { zone, .. }, _) => {
                format!("able to play some lands from their {zone:?}")
            }
            (
                Governed::CastFromLibraryTop {
                    spells: filter,
                    pay_life,
                },
                _,
            ) => library_top_words(filter, pay_life),
            (Governed::CastFromLibraryTopOnceEachTurn { spells: filter }, _) => {
                format!("{} once each turn", library_top_words(filter, false))
            }
            (Governed::CastFromLibraryTopWithParts { spells: filter, .. }, _) => {
                format!("{} for another cost", library_top_words(filter, false))
            }
            (Governed::PlotFromLibraryTop, _) => {
                "able to plot nonland cards from the top of their library".to_owned()
            }
            (Governed::CastFromGraveyard { spells: filter, .. }, _) => {
                format!("able to cast {} from their graveyard", spells(filter))
            }
            (Governed::CastOnceFromGraveyard { spells: filter, .. }, _) => {
                format!(
                    "able to cast one of {} from their graveyard",
                    spells(filter)
                )
            }
            (Governed::CastFromAnyGraveyard { spells: filter, .. }, _) => {
                format!("able to cast {} from any graveyard", spells(filter))
            }
            (Governed::UntapDuringUntapStepOf { .. }, _) => {
                "with permanents that untap during other players' untap steps".to_owned()
            }
            (Governed::DrawDuringDrawStepOf(_), _) => {
                "drawing a card during other players' draw steps".to_owned()
            }
            (Governed::TargetGraveyardCards, _) => {
                "unable to target cards in graveyards".to_owned()
            }
            (Governed::TriggersAgain { .. }, _) => {
                "with triggered abilities that trigger an additional time".to_owned()
            }
            (Governed::EnteringCausesNoTriggers(_), _) => {
                "with permanents whose entering causes no abilities to trigger".to_owned()
            }
            (Governed::EnteringCausesNoTriggersOf { .. }, _) => {
                "with permanents whose entering causes some abilities not to trigger".to_owned()
            }
            (Governed::GetCounters(kind), _) => format!("unable to get {} counters", kind.name()),
            (
                Governed::OfPermanents {
                    rule: PermanentRule::ActivateAsThoughHasty,
                    ..
                },
                _,
            ) => "activating abilities of creatures as though they had haste".to_owned(),
            (
                Governed::OfPermanents {
                    rule: PermanentRule::AttackedByAtMost(limit),
                    ..
                },
                _,
            ) => {
                format!("with planeswalkers that at most {limit} creatures can attack each combat")
            }
            (
                Governed::OfPermanents {
                    rule: PermanentRule::ActivateLoyaltyTwice,
                    ..
                },
                _,
            ) => "with loyalty abilities they may activate twice each turn".to_owned(),
            (Governed::CastExiledWithThis { .. } | Governed::CastOwnedExiledWithThis { .. }, _) => {
                "able to cast the cards a permanent exiled".to_owned()
            }
            (Governed::PlayExiledFreeOnceOnYourTurn, _) => {
                "able to play a card a permanent exiled for free once each turn".to_owned()
            }
            (Governed::PlayFromExile { .. }, _) => "able to play some exiled cards".to_owned(),
            (Governed::CastFromExile { .. }, _) => "able to cast some exiled cards".to_owned(),
            (Governed::PlayFromExileOnceEachTurn { .. }, _) => {
                "able to play one of some exiled cards each turn".to_owned()
            }
            (Governed::SpendAnyTypeToCast(filter), _) => {
                format!("spending mana of any type to cast {}", spells(filter))
            }
            (Governed::SpendAsAnyColorToCast(filter), _) => format!(
                "spending mana as though it were mana of any color to cast {}",
                spells(filter)
            ),
            (Governed::SpendAsAnyColor(_), _) => {
                "spending mana as though it were mana of any color to activate some abilities"
                    .to_owned()
            }
            (Governed::SpendAnyTypeToActivate(_), _) => {
                "spending mana of any type to activate some abilities".to_owned()
            }
            (Governed::Equip(EquipRule::Timing), _) => {
                "activating equip abilities at instant speed".to_owned()
            }
            (Governed::Equip(EquipRule::FirstIsFree), _) => {
                "paying {0} for the first equip ability of each of their turns".to_owned()
            }
            (Governed::Equip(EquipRule::FirstEachTurnIsFree), _) => {
                "paying {0} for the first equip ability of each turn".to_owned()
            }
            (_, When::AsUsual) => "with a rule changed in no way".to_owned(),
            (_, When::Optionally) => "with a rule they may choose not to follow".to_owned(),
        }
    }
}

/// The name of a keyword that [`Governed::GrantPayment`] gives.
pub fn payment_keyword(keyword: Keywords) -> &'static str {
    if keyword.contains(Keywords::DELVE) {
        "delve"
    } else if keyword.contains(Keywords::CONVOKE) {
        "convoke"
    } else {
        "improvise"
    }
}
