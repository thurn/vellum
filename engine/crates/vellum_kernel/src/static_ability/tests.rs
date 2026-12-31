use vellum_card::{
    Amount, CardDef, CastingKind, Comparison, Condition, CounterKind, Face, Filter, Keywords,
    LayerSpec, Modification, Objects, Players, SpecIx, Types, Zone,
};

use super::{
    GraveyardScope, Inputs, LayerResults, Unapplied, applied, check, check_emblem, holds,
    reads_counters, reads_results, shared, state_condition, watched,
};

const GAINS_FLYING: Modification = Modification::AddKeywords(Keywords::FLYING);

fn spec(affected: Objects, condition: Option<Condition>) -> LayerSpec {
    LayerSpec {
        affected,
        condition,
        modifications: &[GAINS_FLYING],
    }
}

const fn at_least(amount: Amount, n: u8) -> Condition {
    Condition::Compare(amount, Comparison::AtLeast, Amount::Fixed(n))
}

const TIME_COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::Time);
const HAS_A_TIME_COUNTER: Condition = at_least(TIME_COUNTERS, 1);
/// Impending's condition (CR 702.176a).
const IMPENDING: Condition =
    Condition::All(&[Condition::Paid(CastingKind::Impending), HAS_A_TIME_COUNTER]);
const CREATURES_YOU_CONTROL: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};

#[test]
fn the_layers_apply_an_ability_of_this_permanent_or_the_one_it_is_attached_to() {
    for affected in [Objects::This, Objects::AttachedTo] {
        assert_eq!(applied(&spec(affected, None)), Ok(()));
    }
    for condition in [
        Condition::Paid(CastingKind::Impending),
        HAS_A_TIME_COUNTER,
        Condition::Not(&HAS_A_TIME_COUNTER),
        IMPENDING,
        Condition::Any(&[HAS_A_TIME_COUNTER, IMPENDING]),
    ] {
        assert_eq!(
            applied(&spec(Objects::This, Some(condition))),
            Ok(()),
            "{condition:?}"
        );
    }
}

/// "Creatures you control get +1/+1", "all artifacts are blue": the layers find the
/// permanents a filter accepts as they apply. Cards in a hand have no layer results, and
/// "mana value X or less" has no X to read.
#[test]
fn a_static_ability_over_the_permanents_a_filter_accepts_is_applied() {
    assert_eq!(applied(&spec(CREATURES_YOU_CONTROL, None)), Ok(()));
    let untapped_cheap = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(
            &const {
                [
                    Filter::Not(&Filter::Tapped),
                    vellum_card::prelude::mana_value_at_most(2),
                ]
            },
        ),
    };
    assert_eq!(applied(&spec(untapped_cheap, None)), Ok(()));
    let in_hand = Objects::All {
        zone: Zone::Hand,
        filter: Filter::Any,
    };
    assert_eq!(applied(&spec(in_hand, None)), Err(Unapplied::Affected));
}

const ATTACKING_TOKENS: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Attacking,
        Filter::Token,
        Filter::Whose(&Players::You),
    ]),
};

/// "Attacking tokens you control have flying", "as long as this creature is attacking", "for
/// each attacking creature": the layers read which creatures are attacking, so the face says it
/// is an input.
#[test]
fn an_ability_that_asks_which_creatures_attack_reads_the_attackers() {
    static ATTACKING: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Attacking,
    };
    static OF_A_SET: LayerSpec = LayerSpec {
        affected: ATTACKING_TOKENS,
        condition: None,
        modifications: &[GAINS_FLYING],
    };
    static OF_ATTACKERS_OF_OPPONENTS: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::AttackingPlayer(&Players::EachOpponent),
        },
        condition: None,
        modifications: &[GAINS_FLYING],
    };
    static WHILE_ATTACKING: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Attacking)),
        modifications: &[GAINS_FLYING],
    };
    static FOR_EACH: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::ModifyPtBy {
            power: &Amount::Count(&ATTACKING),
            toughness: &Amount::Fixed(0),
            signs: vellum_card::PtSigns::Plus,
        }],
    };
    static ABILITIES: [[vellum_card::Ability; 1]; 4] = [
        [vellum_card::Ability::static_ability(&OF_A_SET)],
        [vellum_card::Ability::static_ability(
            &OF_ATTACKERS_OF_OPPONENTS,
        )],
        [vellum_card::Ability::static_ability(&WHILE_ATTACKING)],
        [vellum_card::Ability::static_ability(&FOR_EACH)],
    ];
    for abilities in &ABILITIES {
        let spec = abilities[0].layer().expect("a continuous effect");
        assert_eq!(applied(spec), Ok(()), "{spec:?}");
        let face = Face::EMPTY.abilities(abilities);
        assert_eq!(Inputs::of(&face), Inputs::ATTACKERS, "{spec:?}");
    }
}

/// "Creatures blocking or blocked by this creature have flying": the layers read which creatures
/// block which, and nothing of the attackers a game without blocks would pay for.
#[test]
fn an_ability_that_asks_what_is_in_a_block_with_it_reads_the_blocks() {
    static SPEC: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::InCombatWith(vellum_card::CombatSide::Either, &Objects::This),
        },
        condition: None,
        modifications: &[GAINS_FLYING],
    };
    static ABILITIES: &[vellum_card::Ability] = &[vellum_card::Ability::static_ability(&SPEC)];
    assert_eq!(applied(&SPEC), Ok(()));
    assert_eq!(
        Inputs::of(&Face::EMPTY.abilities(ABILITIES)),
        Inputs::BLOCKS
    );
}

/// A creature that starts or stops attacking marks the layer results stale for the abilities
/// that permanents have, granted ones among them, so an emblem's can't ask it.
#[test]
fn a_granted_ability_may_ask_which_creatures_attack_and_an_emblem_may_not() {
    static SPEC: LayerSpec = LayerSpec {
        affected: ATTACKING_TOKENS,
        condition: None,
        modifications: &[GAINS_FLYING],
    };
    static ABILITIES: &[vellum_card::Ability] = &[vellum_card::Ability::static_ability(&SPEC)];
    static GRANTS: &[Face] = &[Face::EMPTY.grants(ABILITIES)];
    static HAS: &[Face] = &[Face::EMPTY.abilities(ABILITIES)];
    let card = |faces| CardDef {
        name: "Test",
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    };
    assert_eq!(check(&card(GRANTS)), Ok(()));
    assert_eq!(Inputs::of_granted(&ABILITIES[0]), Inputs::ATTACKERS);
    assert_eq!(check(&card(HAS)), Ok(()));
    assert_eq!(check_emblem(&card(HAS)), Err(Unapplied::Unwatched));
}

/// A turn that begins marks the layer results stale for the abilities that permanents have,
/// granted ones among them, so an emblem's can't ask which permanents entered this turn.
#[test]
fn a_granted_ability_may_ask_which_permanents_entered_and_an_emblem_may_not() {
    static SPEC: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnteredThisTurn]),
        },
        condition: None,
        modifications: &[GAINS_FLYING],
    };
    static ABILITIES: &[vellum_card::Ability] = &[vellum_card::Ability::static_ability(&SPEC)];
    static GRANTS: &[Face] = &[Face::EMPTY.grants(ABILITIES)];
    static HAS: &[Face] = &[Face::EMPTY.abilities(ABILITIES)];
    let card = |faces| CardDef {
        name: "Test",
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    };
    assert_eq!(check(&card(GRANTS)), Ok(()));
    assert_eq!(Inputs::of_granted(&ABILITIES[0]), Inputs::TURN);
    assert_eq!(check(&card(HAS)), Ok(()));
    assert_eq!(Inputs::of(&HAS[0]), Inputs::TURN);
    assert_eq!(check_emblem(&card(HAS)), Err(Unapplied::Unwatched));
}

/// Nothing marks the layer results stale for an emblem's ability, so the table refuses one that
/// asks which creatures are tapped, as it refuses every other input of the layers.
#[test]
fn an_emblem_cannot_ask_which_creatures_are_tapped() {
    static SPEC: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        },
        condition: None,
        modifications: &[GAINS_FLYING],
    };
    static ABILITIES: &[vellum_card::Ability] = &[vellum_card::Ability::static_ability(&SPEC)];
    static FACES: &[Face] = &[Face::EMPTY.abilities(ABILITIES)];
    let emblem = CardDef {
        name: "Test",
        shape: vellum_card::definition::Shape::Single,
        faces: FACES,
        tokens: &[],
    };
    assert_eq!(check_emblem(&emblem), Err(Unapplied::Unwatched));
}

/// "As long as you've cast an instant or sorcery spell this turn" is read as the layer applies,
/// and the beginning of a turn changes it.
#[test]
fn a_condition_may_ask_what_a_player_cast_this_turn() {
    const SPELL: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));
    let cast = |players| Condition::CastSpellThisTurn(players, &SPELL);
    for players in [Players::You, Players::EachOpponent] {
        let condition = cast(players);
        assert_eq!(applied(&spec(Objects::This, Some(condition))), Ok(()));
        assert!(reads_results(&condition));
        assert_eq!(super::condition::inputs_read(&condition), Inputs::TURN);
    }
    assert_eq!(
        applied(&spec(Objects::This, Some(cast(Players::Chosen)))),
        Err(Unapplied::Condition)
    );
}

/// "Creatures you control with flying get +1/+1" finds its set in layer 7, after every keyword
/// is settled, and so does an effect that asks for permanents with no abilities, which must begin
/// there. No layer reads a power to find a set.
#[test]
fn a_power_and_toughness_change_finds_its_set_by_a_keyword() {
    const FLIERS: Objects = creatures(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
    ]);
    const PLAIN: Objects = creatures(&[Filter::Types(Types::CREATURE), Filter::NoAbilities]);
    assert_eq!(applied(&of(FLIERS, &[BIGGER])), Ok(()));
    assert_eq!(applied(&of(Objects::Other(&FLIERS), &[BIGGER])), Ok(()));
    assert_eq!(applied(&of(PLAIN, &[BIGGER])), Ok(()));
    assert_eq!(
        applied(&of(PLAIN, &[GAINS_FLYING])),
        Err(Unapplied::Affected)
    );
    let powerful = Objects::All {
        zone: Zone::Battlefield,
        filter: vellum_card::prelude::power_at_most(1),
    };
    for modifications in [&[BIGGER][..], &[GAINS_FLYING]] {
        assert_eq!(
            applied(&of(powerful, modifications)),
            Err(Unapplied::Affected)
        );
    }
}

/// "Creatures you control with first strike have double strike" and "creatures you control with
/// toxic have lifelink" find their sets in layer 6, where the layers order them after the effects
/// that give the keyword. With a part in an earlier layer, either would find its set before any
/// ability is known (see CR 613.6).
#[test]
fn an_effect_that_begins_in_layer_6_or_7_finds_its_set_by_a_keyword_or_toxic() {
    const FIRST_STRIKERS: Filter = Filter::Keywords(Keywords::FIRST_STRIKE);
    const ARTIFACT: Modification = Modification::AddTypes(Types::ARTIFACT);
    for (asked, affected) in [
        (
            FIRST_STRIKERS,
            creatures(&[Filter::Types(Types::CREATURE), FIRST_STRIKERS]),
        ),
        (
            Filter::WithToxic,
            creatures(&[Filter::Types(Types::CREATURE), Filter::WithToxic]),
        ),
    ] {
        for (modifications, in_layer_6) in [
            (&[BIGGER][..], false),
            (&[GAINS_FLYING], true),
            (&[BIGGER, GAINS_FLYING], true),
        ] {
            let spec = of(affected, modifications);
            assert_eq!(applied(&spec), Ok(()));
            assert_eq!(super::reads_keywords_in_layer_6(&spec), in_layer_6);
        }
        for modifications in [&[ARTIFACT][..], &[ARTIFACT, GAINS_FLYING]] {
            assert_eq!(
                applied(&of(affected, modifications)),
                Err(Unapplied::Affected)
            );
        }
        let everywhere = of(Objects::Everywhere(asked), &[GAINS_FLYING]);
        assert_eq!(applied(&everywhere), Err(Unapplied::Affected));
    }
    let every_creature = creatures(&[Filter::Types(Types::CREATURE)]);
    assert!(!super::reads_keywords_in_layer_6(&of(
        every_creature,
        &[GAINS_FLYING]
    )));
}

const BIGGER: Modification = Modification::ModifyPt(1, 1);

const fn creatures(filters: &'static [Filter]) -> Objects {
    Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(filters),
    }
}

const fn of(affected: Objects, modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected,
        condition: None,
        modifications,
    }
}

/// "As long as an opponent has three or more poison counters" compares the most that one
/// opponent has. Their sum is no amount a static ability may compare.
#[test]
fn a_condition_may_compare_a_players_counters() {
    static YOURS: Amount = Amount::PlayerCounters(Players::You, CounterKind::Poison);
    for amount in [YOURS, Amount::Most(Players::EachOpponent, &YOURS)] {
        let condition = at_least(amount, 3);
        assert_eq!(applied(&spec(Objects::This, Some(condition))), Ok(()));
        assert!(reads_results(&condition));
        assert_eq!(
            super::condition::inputs_read(&condition),
            Inputs::PLAYER_COUNTERS
        );
    }
    let sum = Amount::PlayerCounters(Players::EachOpponent, CounterKind::Poison);
    assert_eq!(
        applied(&spec(Objects::This, Some(at_least(sum, 3)))),
        Err(Unapplied::Condition)
    );
}

/// "+1/+1 for each other creature you control with flying" is read in layer 7, after every
/// keyword is settled, and so is "power is equal to the number of creatures with flying", in
/// layer 7a. Off the battlefield the latter counts the permanents by the same layer results.
#[test]
fn an_amount_counts_by_a_keyword() {
    static FLIERS: Amount = Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Keywords(Keywords::FLYING),
    });
    static GROWS: [Modification; 1] = [Modification::pt_by(
        &FLIERS,
        &FLIERS,
        vellum_card::PtSigns::Plus,
    )];
    static DEFINES: [Modification; 1] = [vellum_card::phrases::power_is(&FLIERS)];
    let of = |modification: &'static [Modification]| LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: modification,
    };
    let grows = of(&GROWS);
    assert_eq!(applied(&grows), Ok(()));
    let defines = of(&DEFINES);
    assert_eq!(applied(&defines), Ok(()));
}

/// The layers read who controls a permanent for "defending player", not who owns it.
#[test]
fn a_bonus_counting_what_the_defending_player_owns_is_refused() {
    static THEY_CONTROL: Amount = Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Whose(&Players::DefendingPlayer),
    });
    static THEY_OWN: Amount = Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Owned(&Players::DefendingPlayer),
    });
    static NONE: Amount = Amount::Fixed(0);
    static CONTROLLED: [Modification; 1] = [Modification::plus_pt_by(&THEY_CONTROL, &NONE)];
    static OWNED: [Modification; 1] = [Modification::plus_pt_by(&THEY_OWN, &NONE)];
    let of = |modifications: &'static [Modification]| LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Attacking)),
        modifications,
    };
    assert_eq!(applied(&of(&CONTROLLED)), Ok(()));
    assert_eq!(applied(&of(&OWNED)), Err(Unapplied::Amount));
}

/// A static ability has no resolution, so nothing was done before it, nothing was
/// targeted and no X was announced.
#[test]
fn a_static_ability_that_needs_a_resolution_is_refused() {
    let target = Objects::Target(SpecIx::new(0));
    for condition in [
        Condition::Did,
        at_least(Amount::ThatMany, 1),
        at_least(Amount::KeptOnTop, 1),
        at_least(Amount::X, 1),
        at_least(Amount::Counters(Objects::Those, CounterKind::Time), 1),
        at_least(Amount::Power(target), 4),
        Condition::Is(target, Filter::Any),
        Condition::Is(Objects::This, vellum_card::prelude::mana_value_at_most_x()),
        Condition::Is(Objects::This, Filter::Whose(&Players::ThatPlayer)),
        Condition::All(&[Condition::Paid(CastingKind::Evoke), Condition::Did]),
        Condition::Not(&Condition::Did),
    ] {
        assert_eq!(
            applied(&spec(Objects::This, Some(condition))),
            Err(Unapplied::Resolving),
            "{condition:?}"
        );
    }
    for affected in [target, Objects::Those] {
        assert_eq!(applied(&spec(affected, None)), Err(Unapplied::Resolving));
    }
}

/// "As long as you control a creature", "as long as it's a creature": the layers read
/// them as the effect's layer applies.
#[test]
fn a_condition_on_what_the_layers_decide_is_read_as_they_apply() {
    for condition in [
        at_least(Amount::Count(&CREATURES_YOU_CONTROL), 1),
        Condition::Is(Objects::This, Filter::Types(Types::CREATURE)),
        Condition::Any(&[
            HAS_A_TIME_COUNTER,
            Condition::Is(Objects::This, Filter::Tapped),
        ]),
    ] {
        assert_eq!(
            applied(&spec(Objects::This, Some(condition))),
            Ok(()),
            "{condition:?}"
        );
        assert!(reads_results(&condition), "{condition:?}");
    }
    for condition in [HAS_A_TIME_COUNTER, IMPENDING] {
        assert!(!reads_results(&condition), "{condition:?}");
    }
}

/// "As long as its power is 4 or greater", "as long as enchanted creature has a +1/+1
/// counter": nothing the layers read.
#[test]
fn a_condition_the_layers_cannot_read_is_refused() {
    for condition in [
        at_least(Amount::Power(Objects::This), 4),
        at_least(
            Amount::Counters(Objects::AttachedTo, CounterKind::PlusOne),
            1,
        ),
        at_least(Amount::Times(2, &TIME_COUNTERS), 2),
        Condition::Is(Objects::Pair, Filter::Types(Types::CREATURE)),
    ] {
        assert_eq!(
            applied(&spec(Objects::This, Some(condition))),
            Err(Unapplied::Condition),
            "{condition:?}"
        );
    }
}

/// "Its power is equal to the number of card types among cards in all graveyards and its
/// toughness is equal to that number plus 1": a characteristic-defining ability whose
/// amounts read the graveyards, which the face declares as an input. Said of another
/// permanent, or with a condition, it is no characteristic-defining ability.
#[test]
fn a_defined_power_and_toughness_may_read_the_graveyards() {
    const TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::Any,
    });
    const DEFINES: &[Modification] = &[vellum_card::phrases::pt_are(
        &TYPES,
        &Amount::Plus(1, &TYPES),
    )];
    static SPEC: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: DEFINES,
    };
    static COUNTED: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(HAS_A_TIME_COUNTER),
        modifications: &[GAINS_FLYING],
    };
    static READS_GRAVEYARDS: &[vellum_card::Ability] =
        &[vellum_card::Ability::static_ability(&SPEC)];
    static READS_COUNTERS: &[vellum_card::Ability] =
        &[vellum_card::Ability::static_ability(&COUNTED)];
    let defines = |affected, condition| LayerSpec {
        affected,
        condition,
        modifications: DEFINES,
    };
    assert_eq!(applied(&defines(Objects::This, None)), Ok(()));
    assert_eq!(
        applied(&defines(CREATURES_YOU_CONTROL, None)),
        Err(Unapplied::SetPower)
    );
    assert_eq!(
        applied(&defines(Objects::This, Some(HAS_A_TIME_COUNTER))),
        Err(Unapplied::SetPower)
    );
    let face = |abilities| Face {
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    };
    assert_eq!(Inputs::of(&face(READS_GRAVEYARDS)), Inputs::GRAVEYARDS);
    assert_eq!(Inputs::of(&face(READS_COUNTERS)), Inputs::COUNTERS);
    assert_eq!(Inputs::of(&face(&[])), Inputs::NONE);
}

#[test]
fn a_condition_reads_the_counters_it_compares() {
    assert!(reads_counters(&IMPENDING, CounterKind::Time));
    assert!(!reads_counters(&IMPENDING, CounterKind::Loyalty));
    assert!(reads_counters(
        &Condition::Not(&HAS_A_TIME_COUNTER),
        CounterKind::Time
    ));
    assert!(!reads_counters(
        &Condition::Paid(CastingKind::Impending),
        CounterKind::Time
    ));
}

/// "As long as this creature has three or more counters on it" changes with a counter of any kind.
#[test]
fn a_condition_on_counters_of_every_kind_reads_each_kind() {
    const THREE: Condition = Condition::Compare(
        Amount::AllCounters(&Objects::This),
        Comparison::AtLeast,
        Amount::Fixed(3),
    );
    const OF_ANOTHER: Condition = Condition::Compare(
        Amount::AllCounters(&Objects::AttachedTo),
        Comparison::AtLeast,
        Amount::Fixed(3),
    );
    assert!(
        CounterKind::ALL
            .iter()
            .all(|&kind| reads_counters(&THREE, kind))
    );
    assert!(watched(&THREE));
    assert!(!shared(&THREE));
    assert!(!watched(&OF_ANOTHER));
}

/// "As long as there are five or more mana values among cards in your graveyard" is read again as a
/// graveyard changes, and "two or more counters among creatures you control" as any counter does.
#[test]
fn a_condition_that_counts_mana_values_or_counters_among_permanents_is_watched() {
    static YOUR_GRAVEYARD: Objects = Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::You,
        filter: Filter::Any,
    };
    static CREATURES: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    };
    for (amount, input) in [
        (
            Amount::Distinct(vellum_card::Quality::ManaValue, &YOUR_GRAVEYARD),
            Inputs::GRAVEYARDS,
        ),
        (Amount::AllCounters(&CREATURES), Inputs::ANY_COUNTERS),
        // Completing a dungeon marks the results stale whatever a permanent reads.
        (
            Amount::CompletedDungeonsDistinct(Players::You),
            Inputs::NONE,
        ),
    ] {
        let condition = at_least(amount, 2);
        assert!(super::condition::supported(&condition), "{condition:?}");
        assert!(reads_results(&condition), "{condition:?}");
        assert!(watched(&condition) && shared(&condition), "{condition:?}");
        assert_eq!(super::condition::inputs_read(&condition), input);
    }
}

#[test]
fn each_aura_watches_its_own_hosts_graveyard() {
    use vellum_card::effect::build::graveyard_of;
    const HOST: Players = Players::ControllerOf(Objects::AttachedTo);
    let condition = at_least(Amount::Count(&const { graveyard_of(&HOST) }), 7);
    assert!(super::condition::supported(&condition));
    assert!(reads_results(&condition));
    assert!(watched(&condition) && !shared(&condition));
    assert_eq!(
        super::condition::inputs_read(&condition),
        Inputs::GRAVEYARDS
    );
}

#[test]
fn a_granted_ability_cannot_define_power_and_toughness() {
    static SPEC: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[vellum_card::phrases::pt_are(
            &Amount::Fixed(1),
            &Amount::Fixed(2),
        )],
    };
    static FACES: &[Face] = &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .grants(&[vellum_card::Ability::static_ability(&SPEC)])];
    let card = CardDef {
        name: "Test",
        shape: vellum_card::definition::Shape::Single,
        faces: FACES,
        tokens: &[],
    };
    assert_eq!(check(&card), Err(Unapplied::GrantedAmount));
}

const NO_ICE: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Ice),
    Comparison::Equal,
    Amount::Fixed(0),
);

/// "When you control no Islands" (Dandân) and "When this has no ice counters on it" (Dark
/// Depths) compare amounts whose changes mark the layer results stale; "during your turn"
/// changes with no recompute.
#[test]
fn a_state_trigger_comparing_what_the_layers_watch_is_watched() {
    static NO_ISLANDS: Condition = Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(vellum_card::Subtype::Island),
                Filter::Whose(&Players::You),
            ]),
        }),
        Comparison::Equal,
        Amount::Fixed(0),
    );
    static NOT_NO_ICE: Condition = Condition::Not(&NO_ICE);
    static NO_ICE_ON_YOUR_TURN: Condition =
        Condition::All(&[NO_ICE, Condition::TurnOf(Players::You)]);
    assert!(watched(&NO_ISLANDS));
    assert!(watched(&NO_ICE));
    assert!(watched(&NOT_NO_ICE));
    assert!(!watched(&Condition::TurnOf(Players::You)));
    assert!(!watched(&NO_ICE_ON_YOUR_TURN));
}

/// A state trigger that compares counters makes a change in them mark the layer results stale.
#[test]
fn a_state_trigger_that_compares_counters_reads_them() {
    static TRIGGER: vellum_card::Trigger = vellum_card::Trigger::state(&NO_ICE);
    static ABILITIES: &[vellum_card::Ability] = &[vellum_card::Ability::triggered(&TRIGGER)];
    let face = Face {
        abilities: ABILITIES,
        has_mana_cost: true,
        ..Face::EMPTY
    };
    assert_eq!(Inputs::of(&face), Inputs::COUNTERS);
    assert!(state_condition(&ABILITIES[0]).is_some_and(watched));
}

/// Dandân's "When you control no Islands" reads the same for each of its controller's copies,
/// and Dark Depths's "When this has no ice counters on it" reads the counters on each one.
#[test]
fn a_state_trigger_not_reading_counters_has_one_answer_for_its_controllers_copies() {
    static NO_ISLANDS: Condition = Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(vellum_card::Subtype::Island),
                Filter::Whose(&Players::You),
            ]),
        }),
        Comparison::Equal,
        Amount::Fixed(0),
    );
    assert!(shared(&NO_ISLANDS));
    assert!(!shared(&NO_ICE));
    assert!(!shared(&Condition::TurnOf(Players::You)));
}

#[test]
fn large_life_and_counters_compare_in_i64() {
    use crate::format::Format;
    use crate::ids::Seat;
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::state::State;
    use crate::table::{CardTable, GameTable};
    use vellum_card::definition::Shape;

    struct You(Seat);
    impl LayerResults for You {
        fn is(&self, _: Filter) -> bool {
            false
        }
        fn own_hand(&self) -> u32 {
            0
        }
        fn you(&self) -> Seat {
            self.0
        }
        fn graveyard_cards(&self, _: GraveyardScope, _: Filter) -> usize {
            0
        }

        fn exiled_cards(&self, _: Players, _: Filter) -> usize {
            0
        }
        fn graveyard_types(&self, _: GraveyardScope) -> usize {
            0
        }
        fn exiled_card_types(&self) -> u32 {
            0
        }
        fn exiled_with_count(&self, _: crate::query::ExiledCards) -> u32 {
            0
        }
        fn count(&self, _: Filter) -> usize {
            0
        }
        fn different_powers(&self, _: Filter) -> usize {
            0
        }
        fn counter_kinds(&self, _: Filter) -> usize {
            0
        }
        fn counters_on(&self, _: Filter, _: vellum_card::CounterKind) -> usize {
            0
        }
        fn unlocked_doors(&self, _: Filter) -> usize {
            0
        }
        fn devotion(&self, _: vellum_card::Colors) -> u32 {
            0
        }
    }

    static DUMMY: CardDef = CardDef {
        name: "Test Static",
        shape: Shape::Single,
        faces: &[Face {
            name: "Test Static",
            types: Types::CREATURE,
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static TABLE: CardTable = CardTable::new(&[&DUMMY]);
    let deck: &[(u8, &str)] = &[(60, "Test Static")];
    let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
    let slot = s.library(Seat::P0)[0];
    s.board().place(slot, Zone::Battlefield).unwrap();
    let perm = s.current(s.object_ref(slot)).unwrap();
    let over_i32 = i64::from(i32::MAX) + 10;
    s.add_counters(
        perm,
        CounterKind::PlusOne,
        u64::try_from(over_i32).unwrap(),
        false,
    )
    .unwrap();
    s.gain_life(Seat::P0, over_i32).unwrap();

    let at_least_life = Condition::Compare(
        Amount::Counters(Objects::This, CounterKind::PlusOne),
        Comparison::AtLeast,
        Amount::Life(Players::You),
    );
    let at = s
        .battlefield()
        .iter()
        .position(|&b| b == slot)
        .expect("on battlefield");
    assert!(!holds(&s, at, &at_least_life, &You(Seat::P0)));

    s.add_counters(perm, CounterKind::PlusOne, 25, false)
        .unwrap();
    assert!(holds(&s, at, &at_least_life, &You(Seat::P0)));
}

/// A number more than an amount is read when that amount is: "at least 10 greater than your
/// starting life total" only as the layer applies, where the game's format is known, and a sum of
/// printed numbers at any time.
#[test]
fn a_number_more_than_an_amount_is_read_when_the_amount_is() {
    static START: Amount = Amount::StartingLife(Players::You);
    static TALLY: Amount = Amount::Tally(
        Players::You,
        vellum_card::Tally::LifeGained,
        vellum_card::Span::ThisTurn,
    );
    static THREE: Amount = Amount::Fixed(3);
    let than = |amount: &'static Amount| {
        Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Comparison::AtLeast,
            Amount::Plus(10, amount),
        )
    };
    assert!(reads_results(&than(&START)));
    assert!(reads_results(&than(&TALLY)));
    assert!(!reads_results(&than(&THREE)));
}

#[test]
fn emblem_accepts_fixed_spell_cost_rules_and_refuses_dynamic_or_conditional_ones() {
    use vellum_card::{Ability, RuleChange, SpellCost};

    static FIXED: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::Less(1),
    );
    static DYNAMIC: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::LessBy(&Amount::X),
    );
    static CHOSEN: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Chosen(vellum_card::ChosenKind::CreatureType),
        SpellCost::Less(1),
    );

    static FIXED_A: &[Ability] = &[Ability::rule_change(&FIXED)];
    static COND_A: &[Ability] = &[Ability::rule_change(&FIXED).only_if(&HAS_A_TIME_COUNTER)];
    static DYNAMIC_A: &[Ability] = &[Ability::rule_change(&DYNAMIC)];
    static CHOSEN_A: &[Ability] = &[Ability::rule_change(&CHOSEN)];
    static FIXED_F: &[Face] = &[Face::EMPTY.abilities(FIXED_A)];
    static COND_F: &[Face] = &[Face::EMPTY.abilities(COND_A)];
    static DYNAMIC_F: &[Face] = &[Face::EMPTY.abilities(DYNAMIC_A)];
    static CHOSEN_F: &[Face] = &[Face::EMPTY.abilities(CHOSEN_A)];

    let emblem = |faces: &'static [Face]| CardDef {
        name: "Test Emblem",
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    };

    assert_eq!(check_emblem(&emblem(FIXED_F)), Ok(()));
    assert_eq!(check_emblem(&emblem(COND_F)), Err(Unapplied::EmblemAbility));
    assert_eq!(
        check_emblem(&emblem(DYNAMIC_F)),
        Err(Unapplied::EmblemAbility)
    );
    assert_eq!(
        check_emblem(&emblem(CHOSEN_F)),
        Err(Unapplied::EmblemAbility)
    );
}
