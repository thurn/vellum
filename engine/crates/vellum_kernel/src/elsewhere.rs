//! Static abilities with a continuous effect that work in one zone other than the battlefield:
//! a card's in its owner's graveyard, as Wonder's "As long as this card is in your graveyard ...,
//! creatures you control have flying" does, and a spell's own on the stack, as "This spell has
//! cascade as long as there are four or more card types among cards in your graveyard" does. The
//! rules (`vellum_rules`' `continuous::layers::graveyards` and trigger matching) read each where
//! it works, and the layers read none of them from a permanent (see CR 113.6b).
//!
//! Implements: none. Names the abilities and says which the rules apply.

use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Condition, CounterKind, Effect, Face, Filter,
    Governed, LayerSpec, Modification, Objects, Players, Replaced, Replacement, Rewrite,
    RuleChange, SpellCost, Zone, ZoneSet,
};

use crate::event::{EventKind, Listens};
use crate::static_ability::Unapplied;

/// Whether `ability` is an eminence ability that the rules read of a card in the command zone as
/// well ([`Ability::eminence`]): a fixed reduction, for "you", of spells told apart by what they
/// are. A card there has chosen and linked nothing, and no condition is asked of one.
pub fn cheapens_from_command_zone(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Static
        && ability.zones() == ZoneSet::COMMAND_OR_BATTLEFIELD
        && ability.condition().is_none() && ability.rule().is_some_and(|rule| {
        matches!(rule.players, Players::You)
            && matches!(rule.what, Governed::SpellCosts { spells, change: SpellCost::Less(_), .. }
                    if !spells.reads_chosen()
                        && !spells.reads_spell_targets()
                        && spells.shares_card_type_with().is_none())
    })
}

/// The continuous effect of a static ability that works only in `zones`.
fn only_in(ability: &Ability, zones: ZoneSet) -> Option<&'static LayerSpec> {
    ability
        .layer()
        .filter(|_| ability.kind() == AbilityKind::Static && ability.zones() == zones)
}

/// The continuous effect of a static ability that works only in its card's graveyard.
pub fn in_graveyard(ability: &Ability) -> Option<&'static LayerSpec> {
    only_in(ability, ZoneSet::GRAVEYARD)
}

/// The filter, the kind of counter and the number of an ability that works only in its card's
/// graveyard and has permanents enter with counters: "As long as this card is in your graveyard,
/// each Human creature you control enters with an additional +1/+1 counter on it." None of one
/// with an amount, which would have to be read for a card that is no permanent.
pub fn enters_with_counters(ability: &Ability) -> Option<(&'static Filter, CounterKind, u8)> {
    if ability.kind() != AbilityKind::Replacement || ability.zones() != ZoneSet::GRAVEYARD {
        return None;
    }
    match *ability.replacement()? {
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: Rewrite::EntersWithCounters(kind, &Amount::Fixed(n @ 1..)),
        } => Some((objects, kind, n)),
        _ => None,
    }
}

/// The continuous effect of a static ability that works only while its object is a spell, which
/// gives that spell an ability. See CR 113.6e: "An object’s ability that grants it another
/// ability that restricts or modifies how that particular object can be played or cast functions
/// only on the stack."
pub fn on_the_stack(ability: &Ability) -> Option<&'static LayerSpec> {
    only_in(ability, ZoneSet::STACK).filter(|spec| matches!(spec.affected, Objects::This))
}

/// The continuous effect of a static ability that works only while its object is a spell, which
/// changes permanents: "As long as this is on the stack, each creature has [ability]." The layers
/// list it as they list that of a card in a graveyard (`vellum_rules`'
/// `continuous::layers::graveyards`).
pub fn on_the_stack_of_permanents(ability: &Ability) -> Option<&'static LayerSpec> {
    only_in(ability, ZoneSet::STACK).filter(|spec| {
        matches!(
            spec.affected,
            Objects::All {
                zone: Zone::Battlefield,
                ..
            }
        )
    })
}

/// Whether `ability` is one of these, which the rules find where it works.
pub(crate) fn works(ability: &Ability) -> bool {
    in_graveyard(ability).is_some()
        || on_the_stack(ability).is_some()
        || on_the_stack_of_permanents(ability).is_some()
}

/// Whether `face` gives its ability at `grant` only to itself as a spell.
pub(crate) fn given_to_its_spell(face: &Face, grant: usize) -> bool {
    let mut givers = (face.abilities.iter())
        .filter(|ability| {
            (ability.layer()).is_some_and(|spec| {
                (spec.modifications.iter())
                    .any(|m| matches!(m, Modification::Grant(ix) if ix.index() == grant))
            })
        })
        .peekable();
    face.grants[grant].kind() == AbilityKind::Triggered
        && face.grants[grant].zones() == ZoneSet::STACK
        && givers.peek().is_some()
        && givers.all(|ability| on_the_stack(ability).is_some())
}

/// Whether `test` holds of a rule change that `face` makes: one of a static ability, or one that
/// an ability makes as it resolves, "as you cast spells this turn, they gain cascade".
pub fn makes_rule(face: &Face, test: &impl Fn(&RuleChange) -> bool) -> bool {
    face.abilities.iter().any(|ability| {
        ability.rule().is_some_and(test)
            || matches!(ability.body(), Behavior::Data(effect) if effect.any(&|instruction| {
                matches!(instruction, Effect::ChangeRule { rule, .. } if test(rule))
            }))
    })
}

/// Whether `face` gives its ability at `grant` to spells ([`Modification::GrantToCards`] or
/// [`Governed::GrantCastAbility`]), as "Sliver spells you cast have cascade." or "Creature spells
/// you cast have demonstrate." does: one that triggers as its spell is cast.
pub(crate) fn given_to_spells(face: &Face, grant: usize) -> bool {
    if spell_kind(&face.grants[grant]).is_none() {
        return false;
    }
    let by_layer = (face.abilities.iter().filter_map(Ability::layer)).any(|spec| {
        (spec.modifications.iter())
            .any(|m| matches!(m, Modification::GrantToCards(ix) if ix.index() == grant))
    });
    let by_rule = makes_rule(face, &|rule| {
        matches!(
            rule.what,
            Governed::GrantCastAbility { grant: ix, .. }
                | Governed::GrantFirstCastAbility { grant: ix, .. }
                if ix.index() == grant
        )
    });
    by_layer || by_rule
}

/// The kind of event that `ability` listens to as a permanent gives it to a spell, if the rules
/// match it there: the spell being cast.
#[inline]
pub fn spell_kind(ability: &Ability) -> Option<EventKind> {
    kind_of(ability).filter(|&kind| kind == EventKind::Cast && ability.zones() == ZoneSet::STACK)
}

/// The kinds of event the triggered abilities listen to that the faces of `def` give their own
/// spells or others.
pub(crate) fn listens(def: &CardDef) -> Listens {
    (def.faces.iter())
        .flat_map(|face| {
            (0..face.grants.len())
                .filter(|&i| given_to_its_spell(face, i) || given_to_spells(face, i))
                .map(|i| &face.grants[i])
        })
        .filter_map(kind_of)
        .fold(Listens::NONE, |all, kind| all | Listens::event(kind))
}

/// The kind of event that `given`, a triggered ability a spell gives itself, listens to.
pub fn kind_of(given: &Ability) -> Option<EventKind> {
    crate::listener::listens_to(given.trigger()?, given.zones())
        .ok()
        .flatten()
}

/// The first of these abilities of `def` that the rules cannot apply. One in a graveyard, or of a
/// spell about permanents, changes the permanents a filter accepts, "you" being the card's owner or
/// the spell's controller, in one part. Its card is no
/// permanent, so neither its amounts nor its "as long as" may read one of its own.
pub(crate) fn check(def: &CardDef) -> Result<(), Unapplied> {
    let abilities = |face: &'static Face| face.abilities.iter().map(move |ability| (face, ability));
    for (face, ability) in def.faces.iter().flat_map(abilities) {
        let Some(spec) = in_graveyard(ability).or_else(|| on_the_stack_of_permanents(ability))
        else {
            continue;
        };
        let [modification] = spec.modifications else {
            return Err(Unapplied::OffBattlefield);
        };
        let of_permanents = matches!(
            spec.affected,
            Objects::All {
                zone: Zone::Battlefield,
                ..
            }
        );
        if !of_permanents
            || !changes_a_group(face, *modification)
            || !spec.condition.is_none_or(|c| reads_no_source(&c))
        {
            return Err(Unapplied::OffBattlefield);
        }
    }
    Ok(())
}

/// Whether the layers apply `m` for an ability of a card in a graveyard: `m` changes permanents by
/// what it says alone, or gives them an ability that an emblem could.
fn changes_a_group(face: &Face, m: Modification) -> bool {
    if let Modification::Grant(grant) = m {
        return crate::static_ability::gives_an_ability(face, grant.index());
    }
    if let Modification::AddProtection(from) = m {
        return !crate::protection::needs_a_row(from);
    }
    matches!(
        m,
        Modification::ModifyPt(..)
            | Modification::ModifyPtLarge(..)
            | Modification::SetBasePt(Amount::Fixed(_), Amount::Fixed(_))
            | Modification::AddKeywords(_)
            | Modification::AddSupertypes(_)
            | Modification::RemoveSupertypes(_)
    )
}

/// Whether `condition` can be read for a player alone, with no permanent whose ability asks it.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "a condition is refused until someone checks that it reads no permanent"
)]
fn reads_no_source(condition: &Condition) -> bool {
    match condition {
        Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            _,
            Amount::Fixed(_),
        ) => names_no_source(filter),
        Condition::TurnOf(Players::You | Players::EachOpponent) => true,
        Condition::Not(condition) => reads_no_source(condition),
        Condition::All(conditions) | Condition::Any(conditions) => {
            conditions.iter().all(reads_no_source)
        }
        _ => false,
    }
}

/// Whether `filter` asks nothing about the object whose ability it is part of.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "a filter is refused until someone checks that it reads no source"
)]
fn names_no_source(filter: &Filter) -> bool {
    match filter {
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Multicolored
        | Filter::Token
        | Filter::Tapped
        | Filter::InZone(_)
        | Filter::Whose(Players::You | Players::EachOpponent) => true,
        Filter::Not(filter) => names_no_source(filter),
        Filter::All(filters) | Filter::AnyOf(filters) => filters.iter().all(names_no_source),
        _ => false,
    }
}
