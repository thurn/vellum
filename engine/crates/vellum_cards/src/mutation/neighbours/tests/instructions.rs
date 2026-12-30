//! Changes to individual instructions and the operands they read.

use vellum_card::{Behavior, Effect, Objects, Players};

use super::{card, detected_change, mutants, unmutated};

#[test]
fn unearth_can_schedule_the_same_exile_without_carrying_the_creature() {
    detected_change("Dregscape Zombie", "ability 0, step 3", 0, |effect| {
        matches!(effect, Effect::Sequence([
            Effect::ReturnToBattlefield(Objects::This),
            Effect::Modify { objects: Objects::Those, .. },
            Effect::ExiledInstead { objects: Objects::Those, .. },
            Effect::Delay { ability, carrying: None, object: None, player: None },
        ]) if ability.index() == 1)
    });
    let missing = unmutated(card("Dregscape Zombie"));
    assert!(
        !missing
            .iter()
            .any(|line| line.starts_with("ability 0, step 3:")),
        "{missing:?}"
    );
}

#[test]
fn a_plotted_spell_can_cost_more_without_changing_which_card_was_exiled() {
    use vellum_card::{CastTerms, Duration};
    detected_change("Slickshot Show-Off", "ability 1, step 1", 1, |effect| {
        matches!(effect, Effect::Sequence([
            Effect::Exile(Objects::This),
            Effect::PermitCast {
                player: Players::You,
                cards: Objects::Those,
                duration: Duration::Indefinite,
                terms,
            },
        ]) if *terms == CastTerms { costs_more: 1, ..CastTerms::PLOTTED })
    });
}

#[test]
fn a_face_up_exile_does_not_change_the_foretell_permission() {
    use vellum_card::CastTerms;
    let def = card("Kaya's Onslaught");
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 1, step 0"
            && matches!(m.def.front().abilities[1].body(),
            Behavior::Data(Effect::Sequence([
                Effect::Exile(Objects::This),
                Effect::PermitCast { cards: Objects::Those, terms, .. }
            ])) if *terms == CastTerms::FORETOLD)
    }));
    let missing = unmutated(def);
    assert!(
        !missing.contains(&"ability 1, step 1: Objects::Those".to_owned()),
        "{missing:?}"
    );
    assert!(
        !missing
            .iter()
            .any(|line| line.ends_with("KeywordEffect::ExileFaceDown")),
        "{missing:?}"
    );
}

#[test]
fn the_offer_for_the_matching_card_is_independent_of_the_exile() {
    let def = card("Possibility Storm");
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 0, step 0, when found"
            && matches!(
                m.def.front().abilities[0].body(),
                Behavior::Data(Effect::Sequence([
                    Effect::ExileUntil {
                        player: Players::ThatPlayer,
                        when_found: Effect::MayCast {
                            card: Objects::Those,
                            terms: vellum_card::CastTerms { free: false, .. },
                            ..
                        },
                        ..
                    },
                    Effect::PutIntoLibrary { .. },
                ]))
            )
    }));
    let missing = unmutated(def);
    assert!(
        missing.contains(&"ability 0, step 0: Effect::ExileUntil".to_owned()),
        "{missing:?}"
    );
    assert!(
        !missing.contains(&"ability 0, step 0, when found: Objects::Those".to_owned()),
        "{missing:?}"
    );
}

#[test]
fn the_delayed_sacrifice_can_change_which_object_it_sacrifices() {
    let token = card("Jadar, Ghoulcaller of Nephalia").tokens[0];
    let missing = unmutated(token);
    assert!(
        !missing.contains(&"ability 1: Objects::Carried".to_owned()),
        "{missing:?}"
    );
    assert!(
        !missing.contains(&"ability 1: Effect::Sacrifice".to_owned()),
        "{missing:?}"
    );
    assert!(mutants(token).iter().any(|m| m.node == "ability 1"
        && matches!(
            m.def.front().abilities[1].body(),
            Behavior::Data(Effect::Sacrifice(Objects::AttachedTo))
        )));
}

#[test]
fn ward_can_trigger_without_countering_the_spell_or_asking_for_payment() {
    let def = card("Kappa Cannoneer");
    let ward = &def.front().abilities[0];
    assert!(mutants(def).iter().any(|m| {
        let ability = &m.def.front().abilities[0];
        m.node == "ability 0"
            && std::ptr::eq(ability.trigger().unwrap(), ward.trigger().unwrap())
            && matches!(ability.body(), Behavior::Data(Effect::Sequence([])))
    }));
    assert!(!unmutated(def).contains(&"ability 0: Effect::OnStack".to_owned()));
}

#[test]
fn condition_on_the_number_of_cards_taken_mutates_its_comparisons() {
    use vellum_card::{Condition, Taken};
    let def = card("Flow State");
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 0"
            && matches!(
                m.def.front().abilities[0].body(),
                Behavior::Data(Effect::Dig {
                    take: Taken::PutIf {
                        base: 1,
                        condition: Condition::Not(Condition::All(_)),
                        instead: 2,
                    },
                    ..
                })
            )
    }));
    let missing = unmutated(def);
    assert!(
        !missing.contains(&"ability 0: Condition::All".to_owned()),
        "{missing:?}"
    );
    assert!(
        !missing.contains(&"ability 0: Condition::Compare".to_owned()),
        "{missing:?}"
    );
}

#[test]
fn a_repeated_reveal_still_moves_the_cards_it_revealed() {
    use vellum_card::Stop;
    let def = card("Countryside Crusher");
    let all = mutants(def);
    let changes: Vec<_> = all.iter().filter(|m| m.node == "ability 0, then").collect();
    assert_eq!(changes.len(), 1);
    assert!(matches!(
        changes[0].def.front().abilities[0].body(),
        Behavior::Data(Effect::Repeat {
            body: Effect::Reveal(Objects::LibraryTop { .. }),
            stop: Stop::UnlessThen {
                then: Effect::Exile(Objects::Those),
                ..
            },
            ..
        })
    ));
    let missing = unmutated(def);
    assert!(
        !missing.contains(&"ability 0, then: Objects::Those".to_owned()),
        "{missing:?}"
    );
    assert!(
        !missing.contains(&"ability 0, then: Effect::PutIntoGraveyard".to_owned()),
        "{missing:?}"
    );
    assert!(
        !missing.iter().any(|line| line.ends_with("Players::You")),
        "{missing:?}"
    );
}

/// Single-player instructions (`MayCast`, `RevealUntil`, `ExileUntil`, `PutOntoBattlefield`,
/// `ReturnTransformed`) wrap `Players::You` in `ForEachPlayer` with `Players::ThatPlayer`
/// rather than leaving `Players::You` unmutated.
#[test]
fn single_player_instructions_wrap_each_opponent_in_for_each_player() {
    for name in [
        "Malcolm, Alluring Scoundrel",
        "Hermit Druid",
        "Bloodbraid Elf",
        "Emperor of Bones",
        "Era of Enlightenment",
    ] {
        let def = card(name);
        let all = mutants(def);
        assert!(
            all.iter().any(|m| {
                m.neighbour == "Players::EachOpponent"
                    && m.def.faces.iter().flat_map(|f| f.abilities).any(|a| {
                        matches!(a.body(), Behavior::Data(effect) if effect.any(&|e| {
                            matches!(
                                e,
                                Effect::ForEachPlayer {
                                    players: Players::EachOpponent,
                                    ..
                                }
                            )
                        }))
                    })
            }),
            "{name}: expected a ForEachPlayer(EachOpponent) mutant"
        );
        let found = unmutated(def);
        assert!(
            !found.iter().any(|line| line.ends_with("Players::You")),
            "{name}: {found:?}"
        );
    }
}

/// `FlipCoin` mutates between one player and both players, and `RollDie` records fixed-player
/// coverage so neither reports `Players::You` as unmutated.
#[test]
fn flip_coin_and_roll_die_cover_their_player_operand() {
    let crypt = card("Mana Crypt");
    assert!(mutants(crypt).iter().any(|m| matches!(
        m.def.faces[0].abilities[0].body(),
        Behavior::Data(Effect::Sequence([
            Effect::FlipCoin(Players::EachPlayer),
            ..
        ]))
    )));
    let found = unmutated(crypt);
    assert!(
        !found.iter().any(|line| line.ends_with("Players::You")),
        "Mana Crypt: {found:?}"
    );

    let investigator = card("Arcane Investigator");
    let found = unmutated(investigator);
    assert!(
        !found.iter().any(|line| line.ends_with("Players::You")),
        "Arcane Investigator: {found:?}"
    );
}

/// Any-target damage (`Recipients::Both`) mutates its `Objects` operand as well as splitting
/// into players-only and permanents-only.
#[test]
fn any_target_damage_mutates_object_recipients() {
    use vellum_card::Recipients;
    let bolt = card("Lightning Bolt");
    let all = mutants(bolt);
    assert!(all.iter().any(|m| matches!(
        m.def.front().abilities[0].body(),
        Behavior::Data(Effect::DealDamage {
            to: Recipients::Both(Players::Target(_), Objects::This),
            ..
        })
    )));
    let found = unmutated(bolt);
    assert!(
        !found.iter().any(|line| line.ends_with("Objects::Target")),
        "Lightning Bolt: {found:?}"
    );
}

/// Combat `RuleChange` variants mutate their `Objects` operands to valid kernel-accepted
/// neighbours (or record fixed-object coverage where the kernel accepts only `Objects::This`).
#[test]
fn combat_rule_changes_mutate_or_cover_their_objects() {
    use vellum_card::Governed;

    let pacifism = card("Pacifism");
    assert!(mutants(pacifism).iter().any(|m| {
        m.def.front().abilities.iter().any(|a| {
            matches!(
                a.rule().map(|r| r.what),
                Some(Governed::AttackOrBlock(Objects::This))
            )
        })
    }));

    let bloodghast = card("Bloodghast");
    assert!(mutants(bloodghast).iter().any(|m| {
        m.def.front().abilities.iter().any(|a| {
            matches!(
                a.rule().map(|r| r.what),
                Some(Governed::Block(Objects::AttachedTo))
            )
        })
    }));

    let juggernaut = card("Juggernaut");
    assert!(mutants(juggernaut).iter().any(|m| {
        m.def.front().abilities.iter().any(|a| {
            matches!(
                a.rule().map(|r| r.what),
                Some(Governed::BlockedBy {
                    attackers: Objects::AttachedTo,
                    ..
                })
            )
        })
    }));

    let warboss = card("Legion Warboss");
    assert!(mutants(warboss).iter().any(|m| {
        m.def.front().abilities.iter().any(|a| {
            matches!(
                a.body(),
                Behavior::Data(Effect::Sequence([
                    _,
                    Effect::Modify {
                        objects: Objects::This,
                        ..
                    },
                    _,
                ]))
            )
        })
    }));
    assert!(mutants(warboss).iter().any(|m| {
        m.def.front().abilities.iter().any(|a| {
            matches!(
                a.body(),
                Behavior::Data(Effect::Sequence([
                    _,
                    _,
                    Effect::ChangeRule { rule, .. },
                ])) if matches!(rule.what, Governed::MustAttack(Objects::This))
            )
        })
    }));

    for name in [
        "Pacifism",
        "Bloodghast",
        "Juggernaut",
        "Mogg Flunkies",
        "Brazen Borrower",
        "Legion Warboss",
    ] {
        let found = unmutated(card(name));
        assert!(
            !found.iter().any(|line| line.contains(": Objects::")),
            "{name}: {found:?}"
        );
    }
}

/// When `AttachedTo` or `This` fails `CardDef::check` for an instruction's `Objects::This` or
/// `Objects::Target` operand, `objects_in` falls back to `Objects::All` creatures.
#[test]
fn objects_in_falls_back_to_all_creatures_when_primary_candidates_fail_check() {
    use vellum_card::{Ability, Amount, CardDef, Face, Filter, TargetSpec, Types, Zone};

    static BODY: Effect = Effect::Sequence(&[
        Effect::Exile(Objects::Target(vellum_card::SpecIx::new(0))),
        Effect::GainLife {
            player: Players::You,
            amount: Amount::ManaValue(Objects::This),
        },
    ]);
    static DEF: CardDef = Face {
        name: "Synthetic",
        types: Types::CREATURE,
        abilities: &[Ability::triggered(&vellum_card::Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&BODY)],
        ..Face::EMPTY
    }
    .card();
    assert_eq!(DEF.check(), Ok(()));
    let all = mutants(&DEF);
    assert!(all.iter().any(|m| {
        m.node == "ability 0, step 0"
            && matches!(
                m.def.front().abilities[0].body(),
                Behavior::Data(Effect::Sequence([
                    Effect::Exile(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    }),
                    _,
                ]))
            )
    }));
    let found = unmutated(&DEF);
    assert!(
        !found.contains(&"ability 0, step 0: Objects::Target".to_owned()),
        "{found:?}"
    );
}

#[test]
fn divided_damage_keeps_the_recipients_of_its_distribution() {
    for name in ["Rolling Thunder", "Fury"] {
        let missing = unmutated(card(name));
        assert!(
            !missing
                .iter()
                .any(|line| line.ends_with("Objects::Target") || line.ends_with("Players::Target")),
            "{name}: {missing:?}"
        );
    }
}

#[test]
fn returning_a_dead_creature_checks_which_zone_it_is_in() {
    for name in ["Woodfall Primus", "Geralf's Messenger"] {
        let def = card(name);
        assert!(
            mutants(def).iter().any(|m| {
                m.def.front().abilities.iter().any(|a| {
                    matches!(
                        a.body(),
                        Behavior::Data(Effect::PutOntoBattlefield(onto))
                            if onto.objects == Objects::TriggeredOnIn(vellum_card::Zone::Exile)
                    )
                })
            }),
            "{name}"
        );
        let missing = unmutated(def);
        assert!(
            !missing
                .iter()
                .any(|line| line.ends_with("Objects::TriggeredOnIn")),
            "{name}: {missing:?}"
        );
    }
}

#[test]
fn the_sacrificed_creature_and_the_source_have_different_toughness() {
    detected_change("Miren, the Moaning Well", "ability 1", 1, |effect| {
        matches!(
            effect,
            Effect::GainLife {
                player: Players::You,
                amount: vellum_card::Amount::Toughness(Objects::This),
            }
        )
    });
}

#[test]
fn looking_at_a_hand_mutates_its_owner_separately_from_the_viewer() {
    let def = card("Elite Spellbinder");
    let missing = unmutated(def);
    let sites = super::super::sites(def);
    for what in ["Objects::InZoneOf", "Players::Target", "Filter::Any"] {
        assert_eq!(
            sites
                .iter()
                .filter(|s| s.node == "ability 0, step 0" && s.what == what)
                .count(),
            1,
            "{what}"
        );
        assert!(
            !missing.contains(&format!("ability 0, step 0: {what}")),
            "{missing:?}"
        );
    }
    assert!(mutants(def).iter().any(|m| matches!(
        m.def.front().abilities[0].body(),
        Behavior::Data(Effect::Sequence([
            Effect::LookAt {
                player: Players::You,
                cards: Objects::InZoneOf {
                    players: Players::EachOther(Players::Target(_)),
                    ..
                },
            },
            ..
        ]))
    )));
}

#[test]
fn only_the_controller_reference_changes_who_can_pay() {
    let def = card("Daze");
    assert!(mutants(def).iter().any(|m| matches!(
        m.def.front().abilities[0].body(),
        Behavior::Data(Effect::Unless {
            player: Players::ControllerOf(Objects::This),
            effect: Effect::Counter(Objects::Target(_)),
            ..
        })
    )));
    assert!(!unmutated(def).contains(&"ability 0: Objects::Target".to_owned()));
}

#[test]
fn rebound_offers_a_different_card_from_the_source_it_carries() {
    let def = card("Ephemerate");
    assert!(mutants(def).iter().any(|m| matches!(
        m.def.front().abilities[1].body(),
        Behavior::Data(Effect::MayCast {
            card: Objects::AttachedTo,
            ..
        })
    )));
    assert!(!unmutated(def).contains(&"ability 1: Objects::Carried".to_owned()));
}

#[test]
fn keyword_and_set_operands_have_their_own_sites() {
    for (name, what) in [
        ("Living End", "Objects::Those"),
        ("Living End", "Objects::This"),
        ("Dregscape Zombie", "Objects::Those"),
        ("Dregscape Zombie", "Players::EachPlayer"),
        ("Bloodbraid Elf", "Objects::This"),
        ("Bloodbraid Elf", "Objects::Those"),
        ("Noble Hierarch", "Players::You"),
        ("Supply Runners", "Objects::All"),
        ("Coalition Skyknight", "Objects::Paid"),
    ] {
        let missing = unmutated(card(name));
        assert!(
            !missing.iter().any(|line| line.ends_with(what)),
            "{name}: {missing:?}"
        );
    }
}

/// Echo, recover, cumulative upkeep, and proliferate each produce a validated `Effect::NOTHING` mutant.
#[test]
fn echo_recover_cumulative_upkeep_and_proliferate_have_validated_mutants() {
    for (name, bucket) in [
        ("Karmic Guide", "KeywordEffect::Echo"),
        ("Krovikan Rot", "KeywordEffect::Recover"),
        ("Glacial Chasm", "Effect::CumulativeUpkeep"),
        ("Bloated Contaminator", "Effect::Proliferate"),
    ] {
        let def = card(name);
        assert!(
            mutants(def).iter().any(
                |m| ["no echo", "no recover"].contains(&m.neighbour.as_str())
                    || m.neighbour == "no effect"
            ),
            "{name}: expected drop mutant"
        );
        let found = unmutated(def);
        assert!(
            !found.iter().any(|line| line.ends_with(bucket)),
            "{name}: {found:?}"
        );
    }
}

/// `Effect::Modify` mutates single-modification indefinite/while-controlled effects (unearth,
/// suspend) via `Effect::NOTHING` and mutates flanking triggers while clearing `Keywords::FLANKING`.
#[test]
fn modify_mutates_unearth_suspend_and_flanking() {
    for name in ["Dregscape Zombie", "Living End", "Zhalfirin Knight"] {
        let def = card(name);
        let found = unmutated(def);
        assert!(
            !found.iter().any(|line| line.ends_with("Effect::Modify")),
            "{name}: {found:?}"
        );
    }
    assert!(mutants(card("Zhalfirin Knight")).iter().any(|m| {
        !m.def
            .front()
            .keywords
            .contains(vellum_card::Keywords::FLANKING)
    }));
}

/// `Amount::X`, `Amount::Carried`, `Amount::SpellsCastBefore`, `Amount::ManaValue` (cascade),
/// `Amount::Divided` (X and fixed), and `Amount::Fixed` in flag tally conditions (bloodthirst)
/// all produce validated mutants.
#[test]
fn x_carried_storm_cascade_divided_and_bloodthirst_amounts_mutate() {
    for (name, bucket) in [
        ("Walking Ballista", "Amount::X"),
        ("Death Wind", "Amount::X"),
        ("Screaming Nemesis", "Amount::Carried"),
        ("Tendrils of Agony", "Amount::SpellsCastBefore"),
        ("Bloodbraid Elf", "Amount::ManaValue"),
        ("Rolling Thunder", "Amount::Divided"),
        ("Fury", "Amount::Divided"),
        ("Fury", "Effect::DealDamage"),
        ("Stormblood Berserker", "Amount::Fixed"),
    ] {
        let def = card(name);
        let found = unmutated(def);
        assert!(
            !found.iter().any(|line| line.ends_with(bucket)),
            "{name}: {found:?}"
        );
    }
}

#[test]
fn an_optional_clash_keeps_the_branch_that_reads_its_result() {
    use vellum_card::{Condition, KeywordEffect};
    let def = card("Whirlpool Whelm");
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 0, step 0"
            && matches!(
                m.def.front().abilities[0].body(),
                Behavior::Data(Effect::Sequence([
                    Effect::May {
                        player: Players::You,
                        effect: Effect::Keyword(KeywordEffect::Clash {
                            opponent: Players::EachOpponent
                        }),
                    },
                    Effect::If {
                        condition: Condition::WonClash,
                        ..
                    },
                    ..
                ]))
            )
    }));
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.ends_with("KeywordEffect::Clash"))
    );
}

#[test]
fn investigate_can_be_another_players_and_happen_once_more() {
    use vellum_card::KeywordEffect;
    let def = card("Tamiyo, Inquisitive Student");
    let investigates = |wanted: &dyn Fn(Players, u8) -> bool| {
        mutants(def).iter().any(|m| {
            m.def.front().abilities.iter().any(|a| {
                matches!(
                    a.body(),
                    Behavior::Data(&Effect::Keyword(&KeywordEffect::Investigate {
                        player,
                        count,
                        ..
                    })) if wanted(player, count)
                )
            })
        })
    };
    assert!(investigates(
        &|player, count| player == Players::You && count == 2
    ));
    assert!(investigates(
        &|player, count| player != Players::You && count == 1
    ));
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.ends_with("KeywordEffect::Investigate"))
    );
}

#[test]
fn extort_can_gain_one_more_life_than_the_opponents_lost() {
    use vellum_card::{Amount, Condition};
    let def = card("Syndic of Tithes");
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 0, step 1, then, step 1"
            && matches!(
                m.def.front().abilities[0].body(),
                Behavior::Data(Effect::Sequence([
                    Effect::MayPay { .. },
                    Effect::If {
                        condition: Condition::Did,
                        then: Effect::Sequence([
                            Effect::LoseLife {
                                amount: Amount::Fixed(1),
                                ..
                            },
                            Effect::GainLife {
                                amount: Amount::Plus(1, Amount::ThatMany),
                                ..
                            },
                        ]),
                        ..
                    },
                ]))
            )
    }));
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.ends_with("Amount::ThatMany"))
    );
}

#[test]
fn squad_can_change_the_copy_count_independently_of_its_condition() {
    use vellum_card::{Amount, PaidAmount};
    let def = card("Powder Ganger");
    let original = def.front().abilities[0].condition();
    assert!(mutants(def).iter().any(|m| {
        let ability = &m.def.front().abilities[0];
        ability.condition() == original
            && matches!(
                ability.body(),
                Behavior::Data(Effect::CreateCopies {
                    count: Amount::Plus(1, Amount::Paid(PaidAmount::TimesKicked)),
                    ..
                })
            )
    }));
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.ends_with("Amount::Paid(PaidAmount::TimesKicked)"))
    );
}

#[test]
fn a_reflexive_trigger_can_carry_a_smaller_target_limit() {
    use vellum_card::{Amount, Condition};
    let def = card("Miasma Demon");
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 0, step 1"
            && matches!(m.def.front().abilities[0].body(),
                Behavior::Data(Effect::Sequence([_, Effect::Reflexive {
                    condition: Some(Condition::Did),
                    ability,
                    carrying: Some(Amount::Half { of: Amount::ThatMany, round_up: false }),
                    object: None,
                }])) if ability.index() == 1)
    }));
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.ends_with("Amount::ThatMany"))
    );
}
