use super::{one_face, render};
use crate::{CardDef, CastingOption, Face, Keywords, Types, mana};

#[test]
fn earthbend_return_names_the_land_and_both_destinations() {
    assert_eq!(
        crate::render::render_ability_read(&crate::EARTHBEND_RETURN, &crate::Words::NONE),
        "When that land dies or is put into exile, return it to the battlefield tapped under your control."
    );
}

#[test]
fn devoid_renders_before_kicker_and_other_keywords() {
    static CARD: CardDef = one_face(
        "Test Creature",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .keywords(Keywords::DEVOID.union(Keywords::FLYING))
            .casting(&[CastingOption::Kicker {
                cost: mana("{1}{C}"),
                min_x: 0,
                parts: &[],
            }])],
    );
    let text = render(&CARD);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "Devoid (This card has no color.)");
    assert!(lines[1].starts_with("Kicker {1}{C}"), "{text}");
    assert_eq!(lines[2..], ["Flying"]);
}

/// {C/W} counts as a white symbol of the cost, and is written as itself after the plain ones.
#[test]
fn a_cost_with_colorless_hybrid_symbols_is_written_in_color_order() {
    static CARD: CardDef = one_face(
        "Test Creature",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .casting(&[CastingOption::Kicker {
                cost: mana("{1}{W}{C/W}{C/U}{C/U}"),
                min_x: 0,
                parts: &[],
            }])],
    );
    assert!(render(&CARD).starts_with("Kicker {1}{W}{C/W}{C/U}{C/U}"));
}

#[test]
fn dual_kicker_renders_combined_line_and_cost_specific_conditions() {
    use crate::effect::build::{draw, gain_life, you};
    use crate::{Ability, CastingKind, Condition, Trigger};
    static DUAL: CardDef = one_face(
        "Test Battlemage",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .casting(&[
                CastingOption::Kicker {
                    cost: mana("{G}"),
                    min_x: 0,
                    parts: &[],
                },
                CastingOption::Kicker {
                    cost: mana("{1}{U}"),
                    min_x: 0,
                    parts: &[],
                },
            ])
            .abilities(&[
                Ability::triggered(&Trigger::CAST)
                    .on_the_stack()
                    .only_if(&Condition::Paid(CastingKind::Kicker))
                    .effect(&draw(you(), 1)),
                Ability::triggered(&Trigger::CAST)
                    .on_the_stack()
                    .only_if(&Condition::Paid(CastingKind::SecondKicker))
                    .effect(&gain_life(you(), 2)),
            ])],
    );
    let text = render(&DUAL);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "Kicker {G} and/or {1}{U}");
    assert_eq!(
        lines[1],
        "When you cast this spell, if it was kicked with its {G} kicker, draw a card."
    );
    assert_eq!(
        lines[2],
        "When you cast this spell, if it was kicked with its {1}{U} kicker, you gain 2 life."
    );
}

/// Ninja of the Deep Hours' ninjutsu, with Oracle's reminder text, and the parts of its
/// ability as another card would say them.
#[test]
fn ninjutsu_renders_as_its_keyword_with_its_reminder() {
    use crate::{Ability, Filter, Objects, PutOnto};
    static NINJA: CardDef = one_face(
        "Test Ninja",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::ninjutsu(mana("{1}{U}"))])],
    );
    static COMMANDER_NINJA: CardDef = one_face(
        "Test Commander Ninja",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::commander_ninjutsu(mana("{U}{B}"))])],
    );
    static UNBLOCKED: Filter = Filter::All(&[
        Filter::Unblocked,
        Filter::Attacking,
        Filter::Types(Types::CREATURE),
    ]);
    static ATTACKING: PutOnto = PutOnto {
        objects: Objects::This,
        under: Some(crate::Players::You),
        tapped: true,
        linked: false,
        attacking: Some(crate::Attacking::WhatCostAttacked),
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    };
    static RETURN: CardDef = one_face(
        "Test Return",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::activated(crate::Cost::mana(mana("{2}")))
                .effect(&crate::Effect::PutOntoBattlefield(&ATTACKING))])],
    );
    assert_eq!(
        render(&NINJA),
        "Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this \
         card onto the battlefield from your hand tapped and attacking.)"
    );
    assert!(NINJA.front().abilities[0].is_ninjutsu());
    assert!(!NINJA.front().abilities[0].is_commander_ninjutsu());
    assert_eq!(
        render(&COMMANDER_NINJA),
        "Commander ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: \
         Put this card onto the battlefield from your hand or the command zone tapped and \
         attacking.)"
    );
    assert!(COMMANDER_NINJA.front().abilities[0].is_ninjutsu());
    assert!(COMMANDER_NINJA.front().abilities[0].is_commander_ninjutsu());
    let subject = super::super::render_target_subject(
        crate::TargetSpec::one(crate::TargetKind::Permanent, UNBLOCKED),
        &crate::Words::NONE,
        None,
    );
    assert_eq!(subject.as_deref(), Some("an unblocked attacking creature"));
    let text = render(&RETURN);
    assert!(text.contains("tapped and attacking"), "{text}");
}

/// Miracle prints its keyword line last, with Oracle's reminder text, and its linked
/// triggered ability prints nothing of its own.
#[test]
fn miracle_renders_as_its_keyword_line_after_the_spell() {
    use crate::Ability;
    use crate::effect::build::{draw, you};
    static DRAW: crate::Effect = draw(you(), 1);
    static CARD: CardDef = one_face(
        "Test Miracle",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .casting(&[CastingOption::Miracle(mana("{1}{U}"))])
            .abilities(&[Ability::spell().effect(&DRAW), Ability::miracle()])],
    );
    assert_eq!(
        render(&CARD),
        "Draw a card.\nMiracle {1}{U} (You may cast this card for its miracle cost when you draw \
         it if it's the first card you drew this turn.)"
    );
}

/// Frogmite's affinity for artifacts, with Oracle's reminder text.
#[test]
fn affinity_renders_as_its_keyword_with_its_reminder() {
    use crate::{AFFINITY_FOR_ARTIFACTS, Ability};
    static FROG: CardDef = one_face(
        "Test Frog",
        &[Face::EMPTY
            .types(Types::ARTIFACT.union(Types::CREATURE))
            .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])],
    );
    assert_eq!(
        render(&FROG),
        "Affinity for artifacts (This spell costs {1} less to cast for each artifact you \
         control.)"
    );
    assert!(FROG.front().abilities[0].is_affinity());
}

/// A spell's own reduction without a keyword, as Blasphemous Act says it, and a permanent's
/// reduction by its counters, as Animar, Soul of Elements says it.
#[test]
fn a_reduction_by_a_count_renders_its_count() {
    use crate::effect::build::{creature, permanents};
    use crate::{Ability, Amount, CounterKind, Filter, Objects, Players, RuleChange, SpellCost};
    static CREATURES: Amount = Amount::Count(&permanents(creature()));
    static ACT_RULE: RuleChange = RuleChange::costs_less_for_each(&CREATURES);
    static ACT: CardDef = one_face(
        "Test Act",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::rule_change(&ACT_RULE).on_the_stack()])],
    );
    static COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);
    static ELEMENTAL_RULE: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::CREATURE),
        SpellCost::LessBy(&COUNTERS),
    );
    static ELEMENTAL: CardDef = one_face(
        "Test Elemental",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::rule_change(&ELEMENTAL_RULE)])],
    );
    static TYPES: Amount = Amount::Distinct(
        crate::Quality::CardType,
        &crate::effect::build::graveyard_of(&Players::You),
    );
    static TYPES_RULE: RuleChange = RuleChange::costs_less_for_each(&TYPES);
    static DELIRIOUS: CardDef = one_face(
        "Test Delirious",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::rule_change(&TYPES_RULE).on_the_stack()])],
    );
    assert_eq!(
        render(&ACT),
        "This spell costs {1} less to cast for each creature on the battlefield."
    );
    assert_eq!(
        render(&DELIRIOUS),
        "This spell costs {1} less to cast for each card type among cards in your graveyard."
    );
    assert_eq!(
        render(&ELEMENTAL),
        "Creature spells you cast cost {1} less to cast for each +1/+1 counter on this creature."
    );
}

#[test]
fn non_mana_cycling_renders_its_keyword_cost_and_reminder() {
    use crate::{Ability, Cost, CostPart, Filter, render::render_ability};

    const PAY_LIFE: Cost = Cost::of_parts(&[CostPart::Life(2), CostPart::DISCARD]);
    const SACRIFICE_LAND: Cost = Cost::of_parts(&[
        CostPart::sacrifice(Filter::Types(Types::LAND)),
        CostPart::DISCARD,
    ]);
    for (cost, payment) in [
        (PAY_LIFE, "Pay 2 life"),
        (SACRIFICE_LAND, "Sacrifice a land"),
    ] {
        let ability = Ability::cycling_cost(cost);
        assert!(ability.is_cycling());
        assert_eq!(
            render_ability(&ability),
            format!("Cycling—{payment}. ({payment}, Discard this card: Draw a card.)")
        );
    }
}

#[test]
fn hexproof_and_cast_colors_render_as_oracle_clauses() {
    use super::render_ability;
    use crate::effect::build::{change_rule, draw, if_then};
    use crate::{
        Ability, Colors, Condition, Duration, Governed, PlayerRules, Players, RuleChange, When,
    };

    const BLUE_BLACK: Colors = Colors::BLUE.union(Colors::BLACK);
    static HEXPROOF: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::HEXPROOF),
        when: When::AsUsual,
    };
    static HEXPROOF_FROM_COLORS: RuleChange = RuleChange {
        what: Governed::Player(PlayerRules::hexproof_from(BLUE_BLACK)),
        ..HEXPROOF
    };
    static GRANT: crate::Effect = change_rule(&HEXPROOF_FROM_COLORS, Duration::EndOfTurn);
    static DRAW: crate::Effect = if_then(
        Condition::CastSpellOfColor(Players::EachOpponent, BLUE_BLACK),
        &draw(Players::You, 1),
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&HEXPROOF)),
        "You have hexproof."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&GRANT)),
        "Until end of turn, you gain hexproof from blue and from black."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&DRAW)),
        "Draw a card if an opponent has cast a blue or black spell this turn."
    );
}

/// Madness's discard prints nothing of its own: the option's line says the keyword and its
/// reminder, after the spell's text (as Fiery Temper).
#[test]
fn madness_renders_as_its_option_line_alone() {
    use crate::Ability;
    use crate::effect::build::deal_damage_to_any_target;
    static TEMPER: CardDef = one_face(
        "Test Temper",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .casting(&[CastingOption::Madness(mana("{R}"))])
            .abilities(&[
                Ability::spell()
                    .target(&crate::TargetSpec::any_target())
                    .effect(&deal_damage_to_any_target(3)),
                Ability::madness(),
            ])],
    );
    let text = render(&TEMPER);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(
        lines,
        [
            "Test Temper deals 3 damage to any target.",
            "Madness {R} (If you discard this card, discard it into exile. When you do, cast it \
             for its madness cost or put it into your graveyard.)",
        ],
        "{text}"
    );
}

/// Splice's line names the spells it splices onto by their subtype alone (as Glacial Ray).
#[test]
fn splice_renders_its_quality_and_cost_with_reminder_text() {
    use crate::effect::build::deal_damage_to_any_target;
    use crate::words::SubtypeWord;
    use crate::{Ability, Filter, Subtype};
    static ARCANE: Filter = Filter::SubtypeWord(SubtypeWord::new(Subtype::Arcane));
    static RAY: CardDef = one_face(
        "Test Ray",
        &[Face::EMPTY.types(Types::INSTANT).abilities(&[
            Ability::spell()
                .target(&crate::TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(2)),
            Ability::splice_onto(&ARCANE, mana("{1}{R}")),
        ])],
    );
    let text = render(&RAY);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(
        lines[1],
        "Splice onto Arcane {1}{R} (As you cast an Arcane spell, you may reveal this card from \
         your hand and pay its splice cost. If you do, add this card's effects to that spell.)",
        "{text}"
    );
}

/// Staggershock's rebound, after its spell ability, with Oracle's reminder text: the delayed
/// ability is the keyword's, so it prints as the keyword alone.
#[test]
fn rebound_renders_as_its_keyword_with_its_reminder() {
    use crate::Ability;
    use crate::effect::build::{gain_life, you};
    static SHOCK: CardDef = one_face(
        "Test Rebound",
        &[Face::EMPTY.types(Types::INSTANT).abilities(&[
            Ability::spell().effect(&gain_life(you(), 2)),
            Ability::rebound(),
        ])],
    );
    assert_eq!(
        render(&SHOCK),
        "You gain 2 life.\nRebound (If you cast this spell from your hand, exile it as it \
         resolves. At the beginning of your next upkeep, you may cast this card from exile \
         without paying its mana cost.)"
    );
    assert!(SHOCK.front().abilities[1].is_rebound());
    assert!(SHOCK.check().is_ok());
}

/// Epic's delayed ability prints as the keyword alone, and its reminder text speaks of a new target
/// only where the spell has one.
#[test]
fn epic_renders_as_its_keyword_with_its_reminder() {
    use crate::Ability;
    use crate::effect::build::{gain_life, target_player, you};
    static PLAIN: CardDef = one_face(
        "Test Epic",
        &[Face::EMPTY.types(Types::SORCERY).abilities(&[
            Ability::spell().effect(&gain_life(you(), 2)),
            Ability::epic(),
        ])],
    );
    static TARGETED: CardDef = one_face(
        "Test Targeted Epic",
        &[Face::EMPTY.types(Types::SORCERY).abilities(&[
            Ability::spell()
                .target(&crate::TargetSpec::player())
                .effect(&gain_life(target_player(), 2)),
            Ability::epic(),
        ])],
    );
    const EPIC: &str = "Epic (For the rest of the game, you can't cast spells. At the beginning of \
                        each of your upkeeps, copy this spell except for its epic ability.";
    assert_eq!(render(&PLAIN), format!("You gain 2 life.\n{EPIC})"));
    assert_eq!(
        render(&TARGETED),
        format!("Target player gains 2 life.\n{EPIC} You may choose a new target for the copy.)")
    );
    for card in [&PLAIN, &TARGETED] {
        assert!(card.front().abilities[1].is_epic());
        assert!(card.check().is_ok());
    }
}

#[test]
fn an_alternate_crew_cost_still_names_its_source_without_a_face() {
    use crate::prelude::{Ability, Cost, CostPart, CounterKind, Filter};

    static CREW: Ability = Ability::crew_or(&CostPart::OneOf(&[
        Cost::crew(3),
        Cost::part(&CostPart::remove_counter_from(
            CounterKind::Loyalty,
            Filter::Types(Types::PLANESWALKER),
        )),
    ]));
    assert_eq!(
        crate::render::render_ability(&CREW),
        "Crew 3\nYou may remove a loyalty counter from a planeswalker you control rather than pay this permanent's crew cost."
    );
}
