//! Neighbours of a filter that is made of no other filter and names no player.

use vellum_card::words::{SubtypeWord, Words};
use vellum_card::{
    CastNumber, CombatSide, Comparison, CounterKind, Filter, Keywords, StatValue, Subtype,
    Supertypes, Types, Zone,
};

use super::super::{Neighbours, leak, leak_slice, modified, operands, roles};
use super::Scope;
use super::colors::{color_parts, symbol_parts};
use super::compound::shared_parts;

/// Candidate substitutions for a non-compound, non-player filter leaf.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn leaf_parts(filter: Filter, scope: Scope) -> Neighbours<Filter> {
    match filter {
        Filter::Any => scope.narrow_any(),
        // "Artifact" for a type set that holds "creature", and "creature" for one that does
        // not, so that an object of the card's type is excluded by the neighbour.
        Filter::Types(types) => {
            let other = if types.contains(Types::CREATURE) {
                Types::ARTIFACT
            } else {
                Types::CREATURE
            };
            vec![(format!("filter types {other:?}"), Filter::Types(other))]
        }
        Filter::Supertypes(supertypes) => {
            let other = if supertypes.contains(Supertypes::LEGENDARY) {
                Supertypes::SNOW
            } else {
                Supertypes::LEGENDARY
            };
            vec![(
                format!("filter supertypes {other:?}"),
                Filter::Supertypes(other),
            )]
        }
        // Each of its three parts dropped (see CR 700.6).
        Filter::Historic => (0..Filter::HISTORIC_PARTS.len())
            .map(|dropped| {
                let mut parts = Filter::HISTORIC_PARTS.to_vec();
                let part = parts.remove(dropped);
                (
                    format!("historic without {part:?}"),
                    Filter::AnyOf(leak_slice(parts)),
                )
            })
            .collect(),
        Filter::SubtypeWord(word) => subtype_parts(word),
        Filter::ColorWords(words) => color_parts(words),
        Filter::ManaCostHasColor(words) => symbol_parts(words),
        Filter::Colorless => vec![("filter colored".to_owned(), Filter::Colored)],
        Filter::Colored | Filter::SharesColorWithThis => {
            vec![("filter colorless".to_owned(), Filter::Colorless)]
        }
        Filter::Keywords(keywords) => keyword_parts(keywords),
        Filter::Stat { stat, cmp, value } => stat_parts(stat, cmp, value),
        Filter::Named(_) => vec![(
            "filter creatures".to_owned(),
            Filter::Types(Types::CREATURE),
        )],
        Filter::Attacking | Filter::Blocking | Filter::Blocked | Filter::Unblocked => {
            role_parts(filter, scope)
        }
        Filter::AttackingYouOrYourPlaneswalkers | Filter::AttackingAlone => {
            vec![("filter attacking anyone".to_owned(), Filter::Attacking)]
        }
        Filter::Modified | Filter::Equipped | Filter::Multicolored | Filter::ColorCount(_) => {
            modified::swaps(filter)
        }
        // Damage dealt to it by anything, and not by this creature alone.
        Filter::DealtDamageByThisThisTurn | Filter::DealtNoncombatDamageThisTurn => {
            modified::any_damage()
        }
        // Entered in this turn alone.
        Filter::EnteredSinceYourLastTurnEnded => {
            vec![(
                "filter entered this turn".to_owned(),
                Filter::EnteredThisTurn,
            )]
        }
        Filter::PutPlusOneCounterOnThisTurn => modified::any_counter(),
        // Blocking still.
        Filter::BlockedThisTurn => vec![("filter blocking".to_owned(), Filter::Blocking)],
        // Put there at any time in the turn, discarded or not.
        Filter::PutIntoGraveyardThisCombat
        | Filter::DiscardedByYouThisTurn
        | Filter::GraveArrival(_) => vec![(
            "put there this turn".to_owned(),
            Filter::PutIntoGraveyardThisTurn { from: None },
        )],
        // Put there from anywhere, or from the battlefield alone.
        Filter::PutIntoGraveyardThisTurn { from } => {
            let from = if from.is_some() {
                None
            } else {
                Some(Zone::Battlefield)
            };
            vec![(
                format!("put there from {from:?}"),
                Filter::PutIntoGraveyardThisTurn { from },
            )]
        }
        Filter::Tapped
        | Filter::Token
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::Unpaired
        | Filter::OwnedByController
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::SharesColorWithLibraryTop
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::WithCounter(None)
        | Filter::Commander => vec![(format!("not {filter:?}"), Filter::Not(leak(filter)))],
        // The other side of the block, one side of two, or a block with anything.
        Filter::InCombatWith(side, objects) => {
            let sides: &[CombatSide] = match side {
                CombatSide::Blocking => &[CombatSide::BlockedBy],
                CombatSide::BlockedBy => &[CombatSide::Blocking],
                CombatSide::Either => &[CombatSide::Blocking, CombatSide::BlockedBy],
            };
            let anyone = match side {
                CombatSide::Blocking => Some(Filter::Blocking),
                CombatSide::BlockedBy => Some(Filter::Blocked),
                CombatSide::Either => None,
            };
            (sides.iter())
                .map(|&side| (format!("{side:?} it"), Filter::InCombatWith(side, objects)))
                .chain(anyone.map(|role| (format!("{role:?} anything"), role)))
                .collect()
        }
        // The spell before it, if there is one, or the one after it.
        Filter::SpellCastOrdinalThisTurn(number) => {
            let n = number.number();
            [n.saturating_sub(1), n.saturating_add(1)]
                .into_iter()
                .filter(|&other| other > 0 && other != n)
                .map(|other| {
                    let changed = match number {
                        CastNumber::ByCaster(_) => CastNumber::ByCaster(other),
                        CastNumber::ByCasterPaidFrom(_, subtype) => {
                            CastNumber::ByCasterPaidFrom(other, subtype)
                        }
                        _ => CastNumber::InTurn(other),
                    };
                    (
                        format!("spell {other} of the turn"),
                        Filter::SpellCastOrdinalThisTurn(changed),
                    )
                })
                .collect()
        }
        // Attached to anything else, or to nothing.
        Filter::AttachedTo(_) | Filter::AttachedToPlayer(_) => {
            vec![("not attached to it".to_owned(), Filter::Not(leak(filter)))]
        }
        Filter::Enchanted { ours } => vec![(
            format!("enchanted ours {}", !ours),
            Filter::Enchanted { ours: !ours },
        )],
        // With any Aura attached, the source among them.
        Filter::EnchantedByAnother => vec![(
            "enchanted by any Aura".to_owned(),
            Filter::Enchanted { ours: false },
        )],
        Filter::EnchantedByYou => [false, true]
            .into_iter()
            .map(|ours| (format!("enchanted ours {ours}"), Filter::Enchanted { ours }))
            .collect(),
        Filter::WithCounter(Some(kind)) => {
            let other = if kind == CounterKind::PlusOne {
                CounterKind::MinusOne
            } else {
                CounterKind::PlusOne
            };
            vec![(
                format!("with counter {other:?}"),
                Filter::WithCounter(Some(other)),
            )]
        }
        // One counter fewer, and one more.
        Filter::CountersAtLeast(kind, n) => [n.saturating_sub(1), n.saturating_add(1)]
            .into_iter()
            .filter(|&other| other > 0 && other != n)
            .map(|other| {
                let changed = Filter::CountersAtLeast(kind, other);
                (format!("with {other} or more {kind:?} counters"), changed)
            })
            .collect(),
        Filter::Chosen(kind) => vec![(
            format!("not chosen {kind:?}"),
            Filter::Not(leak(Filter::Chosen(kind))),
        )],
        Filter::ChosenNumberIs(stats) => {
            let mut out = vec![(
                "not chosen number".to_owned(),
                Filter::Not(leak(Filter::ChosenNumberIs(stats))),
            )];
            if stats.len() > 1 {
                for i in 0..stats.len() {
                    let mut rest = stats.to_vec();
                    let dropped = rest.remove(i);
                    let rest: &'static [vellum_card::Stat] = Box::leak(rest.into_boxed_slice());
                    out.push((format!("without {dropped:?}"), Filter::ChosenNumberIs(rest)));
                }
            }
            out
        }
        // One quality alone, and none of them.
        Filter::SharesOneOf(qualities, with) => shared_parts(filter, qualities, with),
        // Shares none of them.
        Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_) => {
            vec![("shares no type".to_owned(), Filter::Not(leak(filter)))]
        }
        Filter::SharesCreatureTypeWithThis => vec![(
            "filter types Artifact".to_owned(),
            Filter::Types(Types::ARTIFACT),
        )],
        Filter::InZone(zone) => {
            let other = if zone == Zone::Graveyard {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            };
            vec![(format!("in zone {other:?}"), Filter::InZone(other))]
        }
        _ => Vec::new(),
    }
}

fn keyword_parts(keywords: Keywords) -> Neighbours<Filter> {
    let other = if keywords.contains(Keywords::FLYING) {
        Keywords::DEFENDER
    } else {
        Keywords::FLYING
    };
    vec![(
        format!("filter keywords {other:?}"),
        Filter::Keywords(other),
    )]
}

fn subtype_parts(word: SubtypeWord) -> Neighbours<Filter> {
    let other = match word.read(&Words::NONE) {
        Subtype::Island => Subtype::Mountain,
        Subtype::Plains | Subtype::Swamp | Subtype::Mountain | Subtype::Forest => Subtype::Island,
        // A non-creature subtype excludes changelings, which have every creature type.
        Subtype::Aura => Subtype::Equipment,
        _ => Subtype::Aura,
    };
    vec![(
        format!("filter subtype {other:?}"),
        Filter::SubtypeWord(SubtypeWord::new(other)),
    )]
}

fn role_parts(filter: Filter, scope: Scope) -> Neighbours<Filter> {
    if matches!(scope, Scope::Target(_)) {
        return roles::role_swaps(filter);
    }
    let other = match filter {
        Filter::Attacking => Filter::Blocking,
        Filter::Blocking => Filter::Attacking,
        Filter::Blocked => Filter::Unblocked,
        Filter::Unblocked => Filter::Blocked,
        _ => unreachable!(),
    };
    vec![(format!("role {other:?}"), other)]
}

fn stat_parts(stat: vellum_card::Stat, cmp: Comparison, value: StatValue) -> Neighbours<Filter> {
    // Odd and even are each other's neighbours, and neither is a number that a comparison orders.
    if value.is_parity() {
        let other = if value == StatValue::Odd {
            StatValue::Even
        } else {
            StatValue::Odd
        };
        return vec![(
            format!("filter stat {other:?}"),
            Filter::Stat {
                stat,
                cmp,
                value: other,
            },
        )];
    }
    let is_amount = matches!(value, StatValue::Amount(_));
    // Effect filters refuse `MoreThan`/`Equal` of `StatValue::Amount`: use `AtLeast`/`LessThan`.
    let other = match cmp {
        Comparison::AtLeast => Comparison::LessThan,
        Comparison::AtMost if is_amount => Comparison::AtLeast,
        Comparison::MoreThan => Comparison::AtMost,
        Comparison::LessThan | Comparison::Prime => Comparison::AtLeast,
        Comparison::Equal if is_amount => Comparison::LessThan,
        Comparison::AtMost | Comparison::Equal => Comparison::MoreThan,
    };
    let mut out = vec![(
        format!("filter stat {other:?}"),
        Filter::Stat {
            stat,
            cmp: other,
            value,
        },
    )];
    if let StatValue::XPlus(n) = value {
        let value = n.checked_sub(1).filter(|&n| n > 0);
        for value in [
            value.map_or(StatValue::X, StatValue::XPlus),
            StatValue::XPlus(n.saturating_add(1)),
        ] {
            out.push((
                format!("filter stat {value:?}"),
                Filter::Stat { stat, cmp, value },
            ));
        }
    }
    if let StatValue::Amount(amount) = value {
        out.extend(
            operands::amounts(*amount)
                .into_iter()
                .map(|(name, changed)| {
                    (
                        name,
                        Filter::Stat {
                            stat,
                            cmp,
                            value: StatValue::Amount(leak(changed)),
                        },
                    )
                }),
        );
    }
    out
}
