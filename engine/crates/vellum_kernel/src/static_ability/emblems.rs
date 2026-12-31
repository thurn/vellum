//! Which static abilities of an emblem the layers apply.
//!
//! Implements: none. Checks the static abilities of emblems for the card table.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Face, Filter, LayerSpec, Modification, Objects, Players,
    Recipients, Replaced, Replacement, Rewrite, Zone,
};

use super::Unapplied;

/// The first reason the layers cannot apply a static ability of `emblem`, a card some card
/// of the game gives a player as an emblem (see [CR 114.4]): "Abilities of emblems function
/// in the command zone."
///
/// The layers list an emblem's static abilities with those of the permanents
/// (`vellum_rules`' `layers`), with what they affect found by their filter, "you" read as
/// the emblem's holder. Within a layer its effect applies by the emblem's timestamp (see
/// [CR 613.7a]), which matters to a change that sets a value. A change of power and toughness
/// may count something of the holder alone ([`counts_its_holder`]); any other amount is fixed,
/// since the emblem is no permanent to read one for. One may
/// give the permanents a triggered, activated or plain mana ability, as "Knights you control ...
/// have ward {1}" does ([`gives_an_ability`]). One may have several parts, as "Creatures you
/// control have haste and '{T}: This creature deals damage equal to its power to any target'"
/// does, when they all find the same permanents ([`parts_share_a_group`]).
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
/// [CR 613.7a]: https://yawgatog.com/resources/magic-rules/#R6137a
pub(crate) fn check_emblem(emblem: &CardDef) -> Result<(), Unapplied> {
    let mut abilities = emblem.faces.iter().flat_map(|face| face.abilities);
    // Only an emblem's triggered abilities (`vellum_rules`' trigger matching), its activated
    // abilities (its `casting::legal::activation`), its layer effects, its rules for players,
    // what keeps damage from reducing a life total below a number (its `combat::damage::life_floor`)
    // and what prevents all but some of the damage (its `replacement::damage::shields`) are read from
    // the command zone: anything else, such as another replacement effect, would do nothing, so it is
    // refused.
    if abilities.any(|ability| match ability.kind() {
        AbilityKind::Triggered | AbilityKind::Activated => false,
        AbilityKind::Static => ability.layer().is_none() && ability.rule().is_none(),
        AbilityKind::Replacement => {
            !limits_damage(ability)
                && !(ability.replacement())
                    .is_some_and(|r| matches!(r.rewrite, Rewrite::DamageLifeFloor(_)))
        }
        AbilityKind::Spell | AbilityKind::Mana | AbilityKind::ManaChange => true,
    }) {
        return Err(Unapplied::EmblemAbility);
    }
    let layered = (emblem.faces.iter())
        .flat_map(|face| face.abilities.iter().map(move |ability| (face, ability)))
        .filter(|(_, ability)| ability.kind() == AbilityKind::Static)
        .filter_map(|(face, ability)| Some((face, ability.layer()?)));
    for (face, spec) in layered {
        // "Instant and sorcery cards in your graveyard have retrace", which the casting rules ask of
        // a card there. The layers list it with the static abilities of permanents that reach other
        // zones (`State::retrace_from`).
        let gives_retrace = matches!(
            (spec.affected, spec.modifications),
            (Objects::Everywhere(filter), [Modification::GrantRetrace])
                if super::read_by_the_layers(filter)
        );
        if !gives_retrace
            && !matches!(
                spec.affected,
                Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }
            )
        {
            return Err(Unapplied::EmblemAffected);
        }
        if spec.condition.is_some() {
            return Err(Unapplied::EmblemCondition);
        }
        if !parts_share_a_group(spec) {
            return Err(Unapplied::EmblemParts);
        }
        if !gives_retrace && !spec.modifications.iter().all(|&m| changes_a_group(face, m)) {
            return Err(Unapplied::EmblemModification);
        }
        if super::Inputs::of_effect(spec) != super::Inputs::NONE {
            return Err(Unapplied::Unwatched);
        }
    }
    check_rules(emblem)
}

/// Whether `ability`, of an emblem, says "If a source would deal damage to [recipients], prevent all
/// but N of that damage" in a way the rules read from the command zone: with no condition, and of
/// recipients that are players or the permanents a filter accepts, since an emblem is no permanent
/// that could be dealt damage and is attached to none.
pub fn limits_damage(ability: &Ability) -> bool {
    let Some(Replacement {
        replaces: Replaced::Damage(matching),
        rewrite: Rewrite::PreventAllBut(_),
    }) = ability.replacement()
    else {
        return false;
    };
    let players = |players| !matches!(players, Players::Enchanted);
    let permanents = |objects| {
        matches!(
            objects,
            Objects::All {
                zone: Zone::Battlefield,
                ..
            }
        )
    };
    ability.condition().is_none()
        && !matches!(matching.source, Filter::OneOf(_))
        && match matching.to {
            None => true,
            Some(Recipients::Players(who)) => players(who),
            Some(Recipients::Permanents(objects)) => permanents(objects),
            Some(Recipients::Both(who, objects)) => players(who) && permanents(objects),
            Some(_) => false,
        }
}

/// The first rule change of a static ability of `emblem` that nothing reads from the command zone
/// ([`check_emblem`]).
fn check_rules(emblem: &CardDef) -> Result<(), Unapplied> {
    for ability in emblem
        .faces
        .iter()
        .flat_map(|face| face.abilities)
        .filter(|ability| ability.kind() == AbilityKind::Static)
    {
        let Some(rule) = ability.rule() else {
            continue;
        };
        // "Untap all permanents you control during each opponent's untap step" and "You draw a
        // card during each opponent's draw step", which those steps read from the emblems. Neither
        // reads a condition there, and an emblem is no permanent that could untap itself.
        if matches!(
            rule.what,
            vellum_card::Governed::UntapDuringUntapStepOf {
                objects: Objects::All { .. },
                ..
            } | vellum_card::Governed::DrawDuringDrawStepOf(_)
        ) {
            if ability.condition().is_some() {
                return Err(Unapplied::EmblemCondition);
            }
            continue;
        }
        // "Your opponents can't untap more than two permanents during their untap steps", which
        // the untap step reads from the emblems, with no condition.
        if matches!(rule.what, vellum_card::Governed::UntapAtMost { .. }) {
            if ability.condition().is_some() {
                return Err(Unapplied::EmblemCondition);
            }
            continue;
        }
        // "You may play cards exiled with [the planeswalker that gave the emblem]", which the casting
        // module reads from the emblems with the permanent each remembers.
        if of_giver(rule) {
            if ability.condition().is_some() {
                return Err(Unapplied::EmblemCondition);
            }
            continue;
        }
        // A rule for players, one about the creatures a filter accepts that the combat
        // declarations read from the emblems (the Ring's "Your Ring-bearer ... can't be blocked
        // by creatures with greater power"), or a spell-cost rule with no condition and a fixed
        // change ("Artifact spells you cast cost {1} less to cast."), which `spell_cost` reads
        // from the emblems.
        let about_creatures = matches!(
            rule.what,
            vellum_card::Governed::BlockedBy {
                attackers: Objects::All {
                    zone: Zone::Battlefield,
                    ..
                },
                ..
            } | vellum_card::Governed::AttackDespiteDefender(Objects::All {
                zone: Zone::Battlefield,
                ..
            })
        );
        // "You may activate loyalty abilities of planeswalkers you control on any player's turn
        // any time you could cast an instant", which `permanent_rules` reads from the emblems.
        let loyalty_timing = ability.condition().is_none()
            && crate::rule_changes::RuleKind::of(rule)
                == Ok(crate::rule_changes::RuleKind::LoyaltyAsInstant)
            && matches!(
                rule.what,
                vellum_card::Governed::ActivateLoyaltyAbilities(Objects::All { .. })
            );
        let spell_cost = ability.condition().is_none()
            && crate::rule_changes::RuleKind::of(rule)
                == Ok(crate::rule_changes::RuleKind::SpellCost)
            && matches!(
                rule.what,
                vellum_card::Governed::SpellCosts {
                    spells,
                    change: vellum_card::SpellCost::Less(_)
                        | vellum_card::SpellCost::More(_)
                        | vellum_card::SpellCost::LessMana(_)
                        | vellum_card::SpellCost::LessColoredMana(_)
                        | vellum_card::SpellCost::MoreColoredMana(_)
                        | vellum_card::SpellCost::AtLeast(_),
                    ..
                } if !spells.reads_spell_targets()
                    && !spells.reads_chosen()
                    && spells.shares_card_type_with().is_none()
            );
        if !about_creatures
            && !loyalty_timing
            && !spell_cost
            && !crate::rule_changes::RuleKind::of(rule)
                .is_ok_and(crate::rule_changes::RuleKind::of_players)
        {
            return Err(Unapplied::EmblemAbility);
        }
        // A change in what a condition reads marks the results stale only for the permanents'.
        if (ability.condition())
            .is_some_and(|c| super::condition::inputs_read(c) != super::Inputs::NONE)
        {
            return Err(Unapplied::Unwatched);
        }
    }
    Ok(())
}

/// Whether `rule`, of an emblem, is about the cards exiled with the permanent that gave the emblem.
const fn of_giver(rule: &vellum_card::RuleChange) -> bool {
    matches!(rule.what, vellum_card::Governed::PlayExiledWithThis)
}

/// Whether an ability of `emblem` speaks of the permanent that gave the emblem.
pub(crate) fn speaks_of_giver(emblem: &CardDef) -> bool {
    (emblem.faces.iter().flat_map(|face| face.abilities))
        .any(|ability| ability.rule().is_some_and(of_giver))
}

/// Whether each part of `spec`, an effect of an emblem, applies to the permanents its first part
/// does (see [CR 613.6]): "If an effect starts to apply in one layer and/or sublayer, it will
/// continue to be applied to the same set of objects in each other applicable layer and/or
/// sublayer".
///
/// The layers find what an emblem affects again for each part, and keep no set from one part to
/// the next as they do for a permanent's ability. That finds the same permanents when every part
/// applies in layer 6 or later and the filter reads only what the layers before 6 settled, so any
/// other effect with several parts is refused.
///
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
fn parts_share_a_group(spec: &LayerSpec) -> bool {
    match spec.modifications {
        [] => false,
        [_] => true,
        parts => {
            let settled = matches!(
                spec.affected,
                Objects::All { filter, .. } if super::read_by_the_layers(filter)
            );
            let changes_types = |m: &Modification| {
                matches!(
                    m,
                    Modification::AddSupertypes(_) | Modification::RemoveSupertypes(_)
                )
            };
            settled && !parts.iter().any(changes_types)
        }
    }
}

/// Whether the layers apply `m` for an ability of an emblem's `face` ([`check_emblem`]).
fn changes_a_group(face: &Face, m: Modification) -> bool {
    // A protection the layer results have no bit for is read through the permanent or
    // the resolved effect that gives it, and an emblem is neither.
    if let Modification::AddProtection(from) = m {
        return !crate::protection::needs_a_row(from);
    }
    if let Modification::Grant(grant) = m {
        return gives_an_ability(face, grant.index());
    }
    if let Modification::ModifyPtBy {
        power, toughness, ..
    } = m
    {
        return counts_its_holder(power) && counts_its_holder(toughness);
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

/// Whether `amount` is a number, or is reckoned from something of the emblem's holder that needs no
/// permanent to be read for and marks the layer results stale itself as it changes: their speed or
/// the dungeons they have completed. "Creatures you control ... get +2/+2 for each differently named
/// dungeon you've completed", as the emblem of Ellywick Tumblestrum says.
fn counts_its_holder(amount: &Amount) -> bool {
    if let Amount::Times(_, of) | Amount::Plus(_, of) | Amount::AtMost(_, of) = amount {
        counts_its_holder(of)
    } else {
        matches!(
            amount,
            Amount::Fixed(_)
                | Amount::Speed(Players::You)
                | Amount::CompletedDungeonsDistinct(Players::You)
                | Amount::PlayersLost
                | Amount::RemovedFromDraft(_)
                | Amount::HighestNotedInDraft(_)
        )
    }
}

/// Whether the ability at `grant` in the [`Face::grants`] of the `face` of an emblem, or of a card in
/// a graveyard, is one that it may give permanents: a triggered, an activated or a plain mana ability, which is then an
/// ability of each permanent. "Swamps you control have '{T}: Add {B}{B}{B}{B}.'" gives a mana
/// ability, which the mana solver reads from the abilities each Swamp has, whatever gave it. One
/// with another cost or restricted mana is refused, since neither gives one, and so is a static
/// ability, which would apply only from the layers' next run.
pub(crate) fn gives_an_ability(face: &Face, grant: usize) -> bool {
    (face.grants.get(grant)).is_some_and(|a| {
        matches!(a.kind(), AbilityKind::Triggered | AbilityKind::Activated)
            || crate::table::is_simple(a)
    })
}

/// Whether `emblem` has a static ability: a continuous effect or a rule change for players,
/// which the layers and the player rules read from the emblems of each player.
pub(crate) fn has_static(emblem: &CardDef) -> bool {
    (emblem.faces.iter().flat_map(|face| face.abilities)).any(|ability| {
        ability.kind() == AbilityKind::Static
            && (ability.layer().is_some() || ability.rule().is_some())
    })
}

#[cfg(test)]
mod tests {
    use vellum_card::{Filter, Keywords, Supertypes, Types};

    use super::*;

    const YOUR_CREATURES: Filter =
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

    fn checked(filter: Filter, modifications: &'static [Modification]) -> Result<(), Unapplied> {
        static GRANTS: &[vellum_card::Ability] =
            &[vellum_card::Ability::activated(vellum_card::Cost::TAP)];
        let spec: &'static LayerSpec = Box::leak(Box::new(LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
            condition: None,
            modifications,
        }));
        let abilities = Box::leak(Box::new([vellum_card::Ability::static_ability(spec)]));
        let faces = Box::leak(Box::new([Face::EMPTY.abilities(abilities).grants(GRANTS)]));
        check_emblem(&CardDef {
            name: "Test Emblem",
            shape: vellum_card::definition::Shape::Single,
            faces,
            tokens: &[],
        })
    }

    /// An emblem's effect has several parts only when each is sure to find the same permanents: a
    /// filter that reads keywords could find others once the first part gave one.
    #[test]
    fn an_emblem_has_several_parts_only_on_one_settled_group() {
        const HASTE: Modification = Modification::AddKeywords(Keywords::HASTE);
        const GIVES: Modification = Modification::grant(0);
        const PLUS: Modification = Modification::ModifyPt(1, 1);
        const LEGENDARY: Modification = Modification::AddSupertypes(Supertypes::LEGENDARY);
        const NOT_HASTY: Filter = Filter::Not(&Filter::Keywords(Keywords::HASTE));

        assert_eq!(checked(YOUR_CREATURES, &[HASTE, GIVES]), Ok(()));
        assert_eq!(checked(YOUR_CREATURES, &[PLUS, HASTE]), Ok(()));
        assert_eq!(checked(YOUR_CREATURES, &[]), Err(Unapplied::EmblemParts));
        assert_eq!(
            checked(NOT_HASTY, &[HASTE, GIVES]),
            Err(Unapplied::EmblemParts)
        );
        assert_eq!(
            checked(YOUR_CREATURES, &[LEGENDARY, HASTE]),
            Err(Unapplied::EmblemParts)
        );
        assert_eq!(
            checked(YOUR_CREATURES, &[HASTE, Modification::LoseAllAbilities]),
            Err(Unapplied::EmblemModification)
        );
    }

    /// An emblem limits damage only with no condition, and only to recipients that are read from the
    /// command zone: an emblem is no permanent that could be "this" or enchant one.
    #[test]
    fn an_emblem_limits_damage_to_players_and_filtered_permanents() {
        use vellum_card::DamageMatch;

        const YOURS: Objects = Objects::All {
            zone: Zone::Battlefield,
            filter: YOUR_CREATURES,
        };
        const LEAVES_ONE: fn(Option<Recipients>, Filter) -> Ability = |to, source| {
            let matching = Box::leak(Box::new(DamageMatch {
                source,
                to,
                combat: None,
            }));
            Ability::replacing(Box::leak(Box::new(Replacement::prevents_all_but(
                matching, 1,
            ))))
        };
        for to in [
            None,
            Some(Recipients::Players(Players::You)),
            Some(Recipients::Permanents(YOURS)),
            Some(Recipients::Both(Players::You, YOURS)),
        ] {
            assert!(limits_damage(&LEAVES_ONE(to, Filter::Any)), "{to:?}");
        }
        for to in [
            Recipients::Players(Players::Enchanted),
            Recipients::Permanents(Objects::This),
            Recipients::Permanents(Objects::AttachedTo),
            Recipients::Both(Players::You, Objects::This),
        ] {
            assert!(!limits_damage(&LEAVES_ONE(Some(to), Filter::Any)), "{to:?}");
        }
        assert!(!limits_damage(&LEAVES_ONE(
            None,
            Filter::OneOf(&Objects::This)
        )));
        let other: &'static Replacement = Box::leak(Box::new(Replacement::prevents_some_damage(
            &DamageMatch::ANY,
            1,
        )));
        assert!(!limits_damage(&Ability::replacing(other)));
    }
}
