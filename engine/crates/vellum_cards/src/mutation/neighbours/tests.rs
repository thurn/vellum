//! The nodes [`unmutated`] reports, on real cards.

use vellum_card::{Amount, Behavior, Effect, Objects, Players, Recipients};

use super::{lines, mutants, unmutated, unmutated_except};
use crate::CARDS;
use crate::mutation::{cards_with_mutant, result};

mod instructions;

fn card(name: &str) -> &'static vellum_card::CardDef {
    CARDS.get(name).expect("the card has a definition")
}

/// A node with no neighbour is reported by `unmutated`.
#[test]
fn a_node_with_no_neighbour_is_reported() {
    let found = unmutated(card("Countryside Crusher"));
    assert!(
        found.contains(&"ability 0, then: Objects::Those".to_owned()),
        "{found:?}"
    );
}

/// Each part of Serra Angel, its two keywords, has a neighbour: the keyword dropped.
#[test]
fn a_card_whose_every_node_has_a_neighbour_reports_nothing() {
    assert_eq!(unmutated(card("Serra Angel")), Vec::<String>::new());
}

#[test]
fn a_listed_value_is_left_out() {
    let listed = [("Objects::Those", "a reason")];
    let found = unmutated_except(card("Countryside Crusher"), &listed);
    assert!(
        !found.iter().any(|line| line.ends_with("Objects::Those")),
        "{found:?}"
    );
}

/// The changed instruction must affect the final position of a generated play that still
/// resolves. An invalid answer or a change to an intermediate position would not prove that.
fn detected_change(name: &str, at: &str, index: usize, changed: impl Fn(&Effect) -> bool) {
    let def = card(name);
    let mutant = mutants(def)
        .into_iter()
        .find(|m| {
            m.node == at
                && matches!(m.def.front().abilities[index].body(), Behavior::Data(e) if changed(e))
        })
        .unwrap_or_else(|| panic!("{name}: no valid change at {at}"));
    let table = cards_with_mutant(mutant.def);
    assert!(
        crate::derive::of_card(def).iter().any(|scenario| {
            let original = result(&CARDS, scenario).expect("the original play succeeds");
            result(table, scenario).is_ok_and(|other| other.snapshot != original.snapshot)
        }),
        "{name}: {}",
        mutant.neighbour
    );
}

/// Dark Ritual still adds three black mana when the opponent receives it.
#[test]
fn fixed_mana_can_go_to_the_other_player() {
    detected_change("Dark Ritual", "ability 0", 0, |e| {
        matches!(
            e,
            Effect::AddManaOfKind {
                player: Players::EachOpponent,
                kind: vellum_card::ManaColor::Black,
                amount: Amount::Fixed(3),
            }
        )
    });
    assert!(unmutated(card("Dark Ritual")).is_empty());
}

/// Lightning Bolt can still hit the targeted permanent when both players take damage.
#[test]
fn damage_can_change_only_the_player_of_a_mixed_target() {
    detected_change("Lightning Bolt", "ability 0", 0, |e| {
        matches!(
            e,
            Effect::DealDamage {
                to: Recipients::Both(Players::EachPlayer, Objects::Target(_)),
                amount: Amount::Fixed(3),
            }
        )
    });
    assert!(
        !unmutated(card("Lightning Bolt"))
            .iter()
            .any(|line| line.ends_with("Players::Target"))
    );
}

/// With no site recorded, each node the walk of Dark Ritual meets is one the mutation code
/// never reached.
#[test]
fn a_node_with_no_site_is_reported_as_unvisited() {
    let found = lines(card("Dark Ritual"), &[], &[]);
    assert_eq!(
        found,
        vec![
            "unvisited: Amount x1".to_owned(),
            "unvisited: Players x1".to_owned()
        ]
    );
}

/// The mutation code records a site for every node the walk of a definition meets, so no card
/// file has a node it never reached.
#[test]
fn every_walked_node_of_every_card_has_a_site() {
    let unvisited: Vec<String> = CARDS
        .cards()
        .iter()
        .flat_map(|&def| {
            unmutated(def)
                .into_iter()
                .filter(|line| line.starts_with("unvisited:"))
                .map(move |line| format!("{}: {line}", def.name))
        })
        .collect();
    assert_eq!(unvisited, Vec::<String>::new());
}

/// Unsummon's "return target creature to its owner's hand" names its target, whose neighbour
/// is "this", and the target's filter, whose neighbour is "target artifact".
#[test]
fn a_target_and_its_filter_have_neighbours() {
    let found = unmutated(card("Unsummon"));
    assert!(
        !found
            .iter()
            .any(|line| line.ends_with("Objects::Target") || line.ends_with("Filter::Types")),
        "{found:?}"
    );
}

#[test]
fn a_self_entry_has_no_player_to_change() {
    let def = card("Nest Invader");
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.ends_with("Players::EachPlayer"))
    );
    assert!(
        !super::mutants(def)
            .iter()
            .any(|m| m.kind == super::Kind::TriggerPlayer)
    );
}

/// Knowledge Pool's entry has two occurrences of `EachPlayer`. Its instruction gets a
/// neighbour of its own for the players whose libraries supply the exiled cards.
#[test]
fn an_entry_placeholder_does_not_cover_the_same_player_in_its_effect() {
    let def = card("Knowledge Pool");
    assert!(mutants(def).iter().any(|m| matches!(
        m.def.faces[0].abilities[0].body(),
        Behavior::Data(Effect::ExileLinked(Objects::LibraryTop {
            players: Players::You,
            ..
        }))
    )));
    let found = unmutated(def);
    assert!(
        !found.contains(&"ability 0: Players::EachPlayer".to_owned()),
        "{found:?}"
    );
}

/// Copper Tablet's upkeep has no object. Its trigger and damage instruction can each
/// change the player they name without changing the other one.
#[test]
fn the_upkeep_player_and_damage_recipient_change_independently() {
    let def = card("Copper Tablet");
    let found = unmutated(def);
    assert!(
        !found.contains(&"ability 0, trigger: Subject::A".to_owned()),
        "{found:?}"
    );
    let changes = mutants(def);
    let changes_player = |kind, whose, to| {
        changes.iter().any(|m| {
            let ability = &m.def.front().abilities[0];
            m.kind == kind
                && ability.trigger().is_some_and(|t| t.whose == whose)
                && matches!(ability.body(), Behavior::Data(Effect::DealDamage {
                    to: Recipients::Players(recipient), amount: Amount::Fixed(1)
                }) if *recipient == to)
        })
    };
    assert!(changes_player(
        super::Kind::TriggerPlayer,
        Players::EachOpponent,
        Players::ThatPlayer
    ));
    assert!(changes_player(
        super::Kind::DamageRecipients,
        Players::EachPlayer,
        Players::EachOther(&Players::ThatPlayer)
    ));
    assert!(
        !found
            .iter()
            .any(|line| line.ends_with("Players::EachPlayer")
                || line.ends_with("Players::ThatPlayer")),
        "{found:?}"
    );
}

/// The caster changes independently of the spell filter and the count of spells cast.
#[test]
fn a_cast_player_mutant_keeps_the_second_spell_of_that_caster() {
    use vellum_card::{CastNumber, Filter, Subject, TriggerEvent};
    let def = card("Ledger Shredder");
    let changed = super::mutants(def)
        .into_iter()
        .find(|m| m.kind == super::Kind::TriggerPlayer)
        .unwrap();
    let trigger = changed.def.front().abilities[0].trigger().unwrap();
    assert!(matches!(trigger.event, TriggerEvent::Casts));
    assert!(matches!(trigger.subject, Subject::A(Filter::Any)));
    assert_eq!(trigger.cast_number, Some(CastNumber::ByCaster(2)));
    assert_eq!(trigger.whose, Players::EachOpponent);
}

#[test]
fn the_trigger_player_switches_seats_in_both_directions() {
    for (name, other) in [
        ("Ajani's Pridemate", Players::EachOpponent),
        ("Underworld Dreams", Players::You),
    ] {
        let changed = super::mutants(card(name))
            .into_iter()
            .find(|m| m.kind == super::Kind::TriggerPlayer)
            .unwrap();
        assert_eq!(
            changed.def.front().abilities[0].trigger().unwrap().whose,
            other
        );
    }
}

#[test]
fn an_exploit_trigger_has_separate_event_and_subject_mutants() {
    let def = card("Sidisi, Undead Vizier");
    let found = super::mutants(def);
    for field in ["trigger event", "trigger subject"] {
        assert!(
            found
                .iter()
                .any(|m| m.node == format!("ability 1, {field}"))
        );
    }
}

/// The engine tests whose step it is, but only accepts `EachPlayer` with `next_turn`.
/// Rejecting the proposed listener must leave the player site uncovered.
#[test]
fn a_rejected_trigger_player_still_has_a_gap() {
    let found = unmutated(card("Mishra's Bauble"));
    assert!(
        found.contains(&"ability 1, trigger: Players::EachPlayer".to_owned()),
        "{found:?}"
    );
}

#[test]
fn a_placeholder_accounts_for_exactly_one_subject_filter() {
    for (name, index) in [
        ("Mishra's Bauble", 1),
        ("Ajani's Pridemate", 0),
        ("Underworld Dreams", 0),
        ("Sample Collector", 1),
    ] {
        let def = card(name);
        let node = format!("ability {index}, trigger");
        let filter = format!("{node} subject filter");
        let sites = super::sites(def);
        let matches = sites
            .iter()
            .filter(|s| s.node == filter && s.what == "Filter::Any");
        assert_eq!(matches.count(), 1, "{name}");
        let found = lines(def, &sites, &[]);
        for gap in [
            format!("{node}: Subject::A"),
            format!("{filter}: Filter::Any"),
        ] {
            assert!(!found.contains(&gap), "{name}: {found:?}");
        }
    }
    let found = unmutated(card("Sample Collector"));
    assert!(found.contains(&"ability 1, trigger: TriggerEvent::Reflexive".to_owned()));
}

/// "Whenever you attack" counts the attackers that match the filter.
#[test]
fn a_player_attack_still_reports_its_unmutated_attacker_filter() {
    let found = unmutated(card("Sparring Regimen"));
    assert!(
        found.contains(&"ability 1, trigger: Subject::A".to_owned()),
        "{found:?}"
    );
    assert!(
        found.contains(&"ability 1, trigger subject filter: Filter::Any".to_owned()),
        "{found:?}"
    );
}

#[test]
fn a_creatures_attack_can_watch_the_attached_creature_instead() {
    let def = card("Wingshield Agent");
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 1, trigger subject"
            && matches!(
                m.def.front().abilities[1].trigger().unwrap().subject,
                vellum_card::Subject::AttachedTo
            )
    }));
    assert!(!unmutated(def).contains(&"ability 1, trigger: Subject::This".to_owned()));
}

#[test]
fn fixed_subjects_have_no_gap_or_subject_mutant() {
    for (name, index) in [
        ("Terminus", 1),
        ("Shattering Spree", 0),
        ("Fable of the Mirror-Breaker", 0),
    ] {
        let def = card(name);
        let node = format!("ability {index}, trigger");
        let found = unmutated(def);
        let gap = format!("{node}: Subject::This");
        assert!(!found.contains(&gap), "{name}: {found:?}");
        let subject = format!("{node} subject");
        assert!(!mutants(def).iter().any(|m| m.node == subject), "{name}");
    }
}

/// The two occurrences of "you" in the search can change independently. Neither question
/// may be put to more than one player.
#[test]
fn the_searcher_and_the_owner_are_separate_choices() {
    let mut choices = Vec::new();
    for mutant in mutants(card("Ugin, Eye of the Storms")) {
        if let Behavior::Data(Effect::Sequence(
            [
                Effect::SearchZones {
                    searcher, owner, ..
                },
                ..,
            ],
        )) = mutant.def.faces[0].abilities[4].body()
            && (*searcher, **owner) != (Players::You, Players::You)
        {
            choices.push((*searcher, **owner));
        }
    }
    assert_eq!(choices.len(), 2);
    assert!(choices.contains(&(Players::EachOpponent, Players::You)));
    assert!(choices.contains(&(Players::You, Players::EachOpponent)));
}

/// The Aura grants the damage ability to the enchanted creature. The mutation must reach
/// that ability without changing which creature the Aura can enchant.
#[test]
fn a_granted_damage_ability_has_an_alternate_player() {
    let def = card("Psionic Gift");
    assert!(mutants(def).iter().any(|m| {
        let face = &m.def.faces[0];
        std::ptr::eq(face.abilities, def.faces[0].abilities)
            && matches!(
                face.grants[0].body(),
                Behavior::Data(Effect::DealDamage {
                    to: Recipients::Both(Players::EachPlayer, Objects::Target(_)),
                    amount: Amount::Fixed(1),
                })
            )
    }));
    assert!(
        !unmutated(def)
            .iter()
            .any(|s| s == "granted ability 0: Players::Target")
    );
}

/// Ancient Tomb has two occurrences of "you". The mana recipient is fixed to the controller
/// and covered as a fixed player, while the damage recipient after mana still mutates.
#[test]
fn mana_ability_recipient_is_covered_while_after_mana_still_mutates() {
    let def = card("Ancient Tomb");
    assert!(mutants(def).iter().any(|m| matches!(
        m.def.faces[0].abilities[0].body(),
        Behavior::Data(Effect::Sequence([
            Effect::AddMana {
                player: Players::You,
                ..
            },
            Effect::DealDamage {
                to: Recipients::Players(Players::EachOpponent),
                amount: Amount::Fixed(2)
            }
        ]))
    )));
    for name in ["Llanowar Elves", "Gaea's Cradle", "Ancient Tomb"] {
        let found = unmutated(card(name));
        assert!(
            !found.iter().any(|line| line.ends_with("Players::You")),
            "{name}: {found:?}"
        );
    }
}

#[test]
fn the_player_damaged_can_be_replaced_without_changing_the_discard() {
    let def = card("Hypnotic Specter");
    assert!(mutants(def).iter().any(|m| matches!(
        m.def.faces[0].abilities[0].body(),
        Behavior::Data(Effect::DiscardAtRandom {
            player: Players::EachOther(Players::ThatPlayer),
            count: Amount::Fixed(1)
        })
    )));
    assert!(
        !unmutated(def)
            .iter()
            .any(|s| s.ends_with("Players::ThatPlayer"))
    );
}

/// Switching which player takes extra damage must leave the opponent's permanents and
/// the restriction on the source intact.
#[test]
fn a_replacement_changes_only_the_player_in_its_damage_match() {
    use vellum_card::Replaced;
    let def = card("Torbran, Thane of Red Fell");
    let replacement = def.faces[0].abilities[0].replacement().unwrap();
    let Replaced::Damage(matching) = replacement.replaces else {
        panic!()
    };
    let Some(Recipients::Both(_, objects)) = matching.to else {
        panic!()
    };
    let mut expected = *matching;
    expected.to = Some(Recipients::Both(Players::You, objects));
    assert!(mutants(def).iter().any(|m| {
        m.def.faces[0].abilities[0].replacement().is_some_and(|r| {
            matches!(r.replaces, Replaced::Damage(damage) if *damage == expected)
                && r.rewrite == replacement.rewrite
        })
    }));
    // The permanent filter still names that opponent separately.
    assert!(unmutated(def).contains(&"ability 0: Players::EachOpponent".to_owned()));
}

/// Each leaf and controller inside a compound trigger subject filter mutates one at a time
/// while preserving the rest of the compound filter.
#[test]
fn compound_trigger_subject_filter_mutates_leaves_and_controller_separately() {
    use vellum_card::{Filter, Subject, Types};
    let def = card("Marionette Apprentice");
    let subjects: Vec<Subject> = mutants(def)
        .into_iter()
        .filter_map(|m| m.def.faces[0].abilities[1].trigger().map(|t| t.subject))
        .collect();
    assert!(subjects.iter().any(|s| matches!(
        s,
        Subject::Another(Filter::All([
            Filter::AnyOf([Filter::Types(a), Filter::Types(b)]),
            Filter::Whose(Players::You),
        ])) if *a == Types::ARTIFACT && *b == Types::ARTIFACT
    )));
    assert!(subjects.iter().any(|s| matches!(
        s,
        Subject::Another(Filter::All([
            Filter::AnyOf([Filter::Types(a), Filter::Types(b)]),
            Filter::Whose(Players::You),
        ])) if *a == Types::CREATURE && *b == Types::CREATURE
    )));
    assert!(subjects.iter().any(|s| matches!(
        s,
        Subject::Another(Filter::All([
            Filter::AnyOf([Filter::Types(a), Filter::Types(b)]),
            Filter::Whose(Players::EachOpponent),
        ])) if *a == Types::CREATURE && *b == Types::ARTIFACT
    )));
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.contains("Filter::") || line.ends_with("Players::You")),
        "{:?}",
        unmutated(def)
    );
}

/// A compound `Objects::All` filter mutates its type leaf and stat comparison leaf separately
/// while keeping the other leaf intact.
#[test]
fn compound_objects_filter_mutates_type_and_stat_leaves_separately() {
    use vellum_card::{Comparison, Filter, Stat, StatValue, Types};
    let def = card("Wrath of the Skies");
    let filters: Vec<Filter> = mutants(def)
        .into_iter()
        .filter_map(|m| match m.def.faces[0].abilities[0].body() {
            Behavior::Data(Effect::Sequence(
                [
                    _,
                    _,
                    Effect::Destroy {
                        objects: Objects::All { filter, .. },
                        ..
                    },
                ],
            )) => Some(*filter),
            _ => None,
        })
        .collect();
    assert!(filters.iter().any(|f| matches!(
        f,
        Filter::All([
            Filter::Types(t),
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp: Comparison::AtMost,
                value: StatValue::Amount(Amount::ThatMany),
            },
        ]) if *t == Types::ARTIFACT
    )));
    assert!(filters.iter().any(|f| matches!(
        f,
        Filter::All([
            Filter::Types(t),
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp: Comparison::AtLeast,
                value: StatValue::Amount(Amount::ThatMany),
            },
        ]) if *t == Types::ARTIFACT.union(Types::CREATURE).union(Types::ENCHANTMENT)
    )));
    assert!(
        !unmutated(def).iter().any(|line| line.contains("Filter::")),
        "{:?}",
        unmutated(def)
    );
}

/// A `Filter::Any` on a cast trigger narrows to a restrictive legal neighbour (`Types::CREATURE`).
#[test]
fn any_filter_narrows_to_creatures_where_distinguishable() {
    use vellum_card::{Filter, Subject, Types};
    let def = card("Boromir, Warden of the Tower");
    assert!(mutants(def).iter().any(|m| {
        m.def.faces[0].abilities[0].trigger().is_some_and(
            |t| matches!(t.subject, Subject::A(Filter::Types(types)) if types == Types::CREATURE),
        )
    }));
    assert!(
        !unmutated(def).contains(&"ability 0, trigger subject filter: Filter::Any".to_owned()),
        "{:?}",
        unmutated(def)
    );
}

/// A compound filter with a repeated leaf kind preserves a genuine zero on the second
/// occurrence even when the first occurrence has a valid mutant.
#[test]
fn repeated_filter_leaf_preserves_genuine_zero() {
    use vellum_card::{Ability, Face, Filter, Regeneration, Zone};
    const ABILITIES: &[Ability] = &[Ability::spell().effect(&Effect::Destroy {
        objects: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Whose(&Players::MostLife),
            ]),
        },
        regeneration: Regeneration::Allowed,
    })];
    let base = card("Dark Ritual");
    let def = super::with_face(
        base,
        0,
        Face {
            abilities: ABILITIES,
            ..base.faces[0]
        },
    );
    assert!(mutants(def).iter().any(|m| matches!(
        m.def.faces[0].abilities[0].body(),
        Behavior::Data(Effect::Destroy {
            objects: Objects::All {
                filter: Filter::All([
                    Filter::Whose(Players::EachOpponent),
                    Filter::Whose(Players::MostLife),
                ]),
                ..
            },
            ..
        })
    )));
    let found = unmutated(def);
    assert!(
        found.contains(&"ability 0: Filter::Whose".to_owned()),
        "{found:?}"
    );
    assert!(
        found.contains(&"ability 0: Players::MostLife".to_owned()),
        "{found:?}"
    );
}

/// Heartless Act's two modes each target a creature of their own. Each mode's instruction can
/// name another object in place of its target, and the check accepts the change.
#[test]
fn a_modal_target_has_an_alternative() {
    let def = card("Heartless Act");
    let all = mutants(def);
    for m in 0..2 {
        let node = format!("ability 0, mode {m}");
        assert!(
            all.iter()
                .any(|x| x.node.starts_with(&node) && x.kind == super::Kind::EffectObjects),
            "{node}"
        );
    }
    let found = unmutated(def);
    assert!(
        !found.iter().any(|line| line.ends_with("Objects::Target")
            || (line.contains(", mode ") && line.contains(": Effect::"))),
        "{found:?}"
    );
}

/// Kashi-Tribe Warriors taps the creature it dealt combat damage to and keeps it tapped. Either
/// instruction can name the Warriors instead.
#[test]
fn what_a_trigger_was_about_can_be_the_source_instead() {
    let def = card("Kashi-Tribe Warriors");
    let to_source = mutants(def)
        .into_iter()
        .filter(|m| {
            matches!(
                m.def.faces[0].abilities[0].body(),
                Behavior::Data(Effect::Sequence(steps))
                    if steps.iter().any(|s| matches!(
                        s,
                        Effect::Tap(Objects::This) | Effect::SkipNextUntap(Objects::This)
                    ))
            )
        })
        .count();
    assert_eq!(to_source, 2);
    let found = unmutated(def);
    assert!(
        !found.iter().any(|line| line.contains("Objects::")),
        "{found:?}"
    );
}

/// A spell with no target that exiles what it milled can name the spell itself instead, but
/// never a target it does not have, and every alternative it gets passes the check.
#[test]
fn a_prior_result_is_never_replaced_by_an_unbound_target() {
    use vellum_card::{Ability, Face};
    const ABILITIES: &[Ability] = &[Ability::spell().effect(&Effect::Sequence(&[
        Effect::Mill {
            player: Players::You,
            count: Amount::Fixed(2),
        },
        Effect::Exile(Objects::Those),
    ]))];
    let base = card("Dark Ritual");
    let def = super::with_face(
        base,
        0,
        Face {
            abilities: ABILITIES,
            ..base.faces[0]
        },
    );
    let objects: Vec<String> = mutants(def)
        .into_iter()
        .filter(|m| m.kind == super::Kind::EffectObjects)
        .map(|m| m.neighbour)
        .collect();
    assert_eq!(objects, vec!["Objects::This".to_owned()]);
}

/// A fixed mana term changes its amount while retaining its colour, and a colour swap never
/// stands in for the count.
#[test]
fn fixed_mana_term_retains_colour_when_amount_changes() {
    use vellum_card::{ManaColor, ManaSet};
    let def = card("Llanowar Elves");
    assert!(mutants(def).iter().any(|m| {
        m.kind == super::Kind::ManaProduct
            && m.def.faces[0].abilities[0].produces() == ManaSet::of(ManaColor::Green, 2)
    }));
    let found = unmutated(def);
    assert!(
        !found.iter().any(|line| line.ends_with("Amount::Fixed")),
        "{found:?}"
    );
}

/// A counted mana term (`Gaea's Cradle`) mutates the objects inside its `Amount::Count` while
/// preserving its green mana kind, and a nested formula (`Dark Matter Manipulator`) mutates
/// its inner count while preserving the outer formula.
#[test]
fn counted_amounts_mutate_inner_operands_and_preserve_formula() {
    let cradle = card("Gaea's Cradle");
    assert!(mutants(cradle).iter().any(|m| {
        m.kind == super::Kind::ManaProduct
            && matches!(
                m.def.faces[0].abilities[0].product(),
                [term] if matches!(term.amount, Amount::Count(_))
                    && term.amount != cradle.faces[0].abilities[0].product()[0].amount
            )
    }));
    let found = unmutated(cradle);
    assert!(
        !found.iter().any(|line| line.ends_with("Amount::Count")),
        "{found:?}"
    );

    let manipulator = card("Dark Matter Manipulator");
    let found = unmutated(manipulator);
    assert!(
        !found.iter().any(|line| line.ends_with("Amount::Count")),
        "{found:?}"
    );
}

/// `Amount::Counters` mutates its counter kind while preserving the surrounding instruction.
#[test]
fn counter_amount_mutates_its_counter_kind() {
    use vellum_card::CounterKind;
    let def = card("Ammit Eternal");
    assert!(mutants(def).iter().any(|m| {
        m.kind == super::Kind::Amount
            && matches!(
                m.def.faces[0].abilities[2].body(),
                Behavior::Data(Effect::RemoveCounters {
                    count: Amount::Counters(Objects::This, CounterKind::PlusOne),
                    ..
                })
            )
    }));
    let found = unmutated(def);
    assert!(
        !found.iter().any(|line| line.ends_with("Amount::Counters")),
        "{found:?}"
    );
}

/// A placed player counter (`Wrath of the Skies`) mutates its `CounterKind`, while a keyword
/// whose counter kind is fixed by rule (`Marionette Apprentice`'s fabricate) is not reported
/// as an unmutated `CounterKind::PlusOne`.
#[test]
fn placed_counters_and_fixed_keyword_counters_are_distinguished() {
    use vellum_card::CounterKind;
    let wrath = card("Wrath of the Skies");
    assert!(mutants(wrath).iter().any(|m| {
        m.kind == super::Kind::PlacedCounter
            && matches!(
                m.def.faces[0].abilities[0].body(),
                Behavior::Data(Effect::Sequence(steps))
                    if matches!(
                        steps.first(),
                        Some(Effect::AddPlayerCounters {
                            kind: CounterKind::Poison,
                            ..
                        })
                    )
            )
    }));
    let found = unmutated(wrath);
    assert!(
        !found.iter().any(|line| line.contains("CounterKind::")),
        "{found:?}"
    );

    let marionette = card("Marionette Apprentice");
    let found = unmutated(marionette);
    assert!(
        !found
            .iter()
            .any(|line| line.ends_with("CounterKind::PlusOne")),
        "{found:?}"
    );
}
