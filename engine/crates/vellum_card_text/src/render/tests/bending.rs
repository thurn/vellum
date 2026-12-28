//! Airbend, the bending acts, waterbending {X} and an additional cost no keyword names, in the
//! words of the cards that have them.

use crate::effect::build::{
    airbend, control_player_in_combat, control_player_then_extra_turn, create_copy,
    distribute_among, draw, exile, for_each_player, may_choose, permanents, permit_cast, sequence,
    starting_with_you, target, target_player, that_player, those, you,
};
use crate::filter::Filter;
use crate::render::{render_ability, render_casting_option};
use crate::trigger::{Act, Acts, CastNumber};
use crate::{
    Ability, CardDef, CastTerms, CastingKind, CastingOption, Comparison, Condition, Cost, CostPart,
    CounterKind, Duration, Effect, Face, FaceIx, Objects, Players, Prompt, Purpose, Stat,
    StatValue, TargetKind, TargetSpec, Trigger, Types, Zone, mana,
};

static DRAW: Effect = draw(you(), 1);

/// Airbending Lesson's "Airbend target nonland permanent."
#[test]
fn airbend_renders_as_the_card_says() {
    static AIRBEND: Effect = airbend(target());
    static NONLAND: TargetSpec = TargetSpec::permanent(Filter::Not(&Filter::Types(Types::LAND)));
    assert_eq!(
        render_ability(&Ability::spell().target(&NONLAND).effect(&AIRBEND)),
        "Airbend target nonland permanent."
    );
}

/// The Legend of Yangchen's first chapter, with the order it gives the players' choices.
#[test]
fn a_choice_by_each_player_starting_with_you_renders() {
    static CHOICE: Effect = may_choose(
        that_player(),
        Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &Players::EachOpponent,
            filter: Filter::Stat {
                stat: Stat::ManaValue,
                cmp: Comparison::AtLeast,
                value: StatValue::Number(3),
            },
        },
        Prompt::new(Purpose::Choose).most(1),
    );
    static FROM_YOU: Effect = sequence(&[
        starting_with_you(Players::EachPlayer, &CHOICE),
        exile(those()),
    ]);
    static IN_TURN_ORDER: Effect = sequence(&[
        for_each_player(Players::EachPlayer, &CHOICE),
        exile(those()),
    ]);
    const CHOOSES: &str = "ach player chooses up to one permanent with mana value 3 or greater \
                           from among permanents your opponents control. Exile those permanents.";
    assert_eq!(
        render_ability(&Ability::spell().effect(&FROM_YOU)),
        format!("Starting with you, e{CHOOSES}")
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&IN_TURN_ORDER)),
        format!("E{CHOOSES}")
    );
}

/// What airbend's permission says, as its reminder text means it.
#[test]
fn a_cost_paid_instead_of_the_mana_cost_renders() {
    static CARD: TargetSpec = TargetSpec::one(TargetKind::GraveyardCard, Filter::Any);
    static PERMIT: Effect = permit_cast(
        Players::OwnerOf(Objects::Target(crate::SpecIx::new(0))),
        target(),
        Duration::EndOfTurn,
        CastTerms::AIRBENT,
    );
    let text = render_ability(&Ability::spell().target(&CARD).effect(&PERMIT));
    assert!(
        text.ends_with(" this turn by paying {2} rather than its mana cost."),
        "{text}"
    );
}

/// Avatar Yangchen's "your second spell each turn", which is "their" for another caster.
#[test]
fn a_numbered_cast_says_whose_spell_it_is() {
    static MINE: Trigger =
        Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2));
    static THEIRS: Trigger =
        Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(2));
    assert_eq!(
        render_ability(&Ability::triggered(&MINE).effect(&DRAW)),
        "Whenever you cast your second spell each turn, draw a card."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&THEIRS).effect(&DRAW)),
        "Whenever an opponent casts their second spell each turn, draw a card."
    );
}

/// Curse of Shaken Faith numbers the casts and not the copies.
#[test]
fn a_cast_after_the_first_is_other_than_the_first() {
    static LATER: Trigger = Trigger::casts_or_copies(Players::You, Filter::Any)
        .numbered(CastNumber::ByCasterAtLeast(2));
    assert_eq!(
        render_ability(&Ability::triggered(&LATER).effect(&DRAW)),
        "Whenever you cast a spell other than the first spell you cast each turn or copy a \
         spell, draw a card."
    );
}

/// "Whenever you airbend" and so on, and Avatar Aang's trigger, which names all four.
#[test]
fn the_bending_acts_render_as_the_cards_say() {
    static THEY: Trigger = Trigger::player_acts(Players::EachOpponent, Acts::of(Act::Airbends));
    static YOU: [(Trigger, &str); 5] = [
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Airbends)),
            "Whenever you airbend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Earthbends)),
            "Whenever you earthbend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Firebends)),
            "Whenever you firebend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Waterbends)),
            "Whenever you waterbend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::BENDS),
            "Whenever you waterbend, earthbend, firebend, or airbend, draw a card.",
        ),
    ];
    for (trigger, says) in &YOU {
        assert_eq!(
            render_ability(&Ability::triggered(trigger).effect(&DRAW)),
            *says
        );
    }
    assert_eq!(
        render_ability(&Ability::triggered(&THEY).effect(&DRAW)),
        "Whenever an opponent airbends, draw a card."
    );
}

/// "Waterbend {X}: ...", as an activation cost.
#[test]
fn waterbending_x_renders_as_the_card_says() {
    const COST: Cost = Cost::of(mana("{X}"), &[CostPart::waterbend_x()]);
    assert_eq!(
        render_ability(&Ability::activated(COST).effect(&DRAW)),
        "Waterbend {X}: Draw a card."
    );
}

/// The additional costs a spell offers with no keyword: Flood the Engine's "you may waterbend
/// {2}", one of mana, and one of an action.
#[test]
fn an_unnamed_additional_cost_renders_as_the_card_says() {
    static INSTEAD: Effect =
        crate::effect::build::if_then(Condition::Paid(CastingKind::Additional), &DRAW);
    static PLAIN: CardDef = crate::definition::card("Test", &[Face::EMPTY.types(Types::SORCERY)]);
    const TWO: &[CostPart] = &[CostPart::waterbend(2)];
    const X: &[CostPart] = &[CostPart::waterbend_x()];
    const ARTIFACT: &[CostPart] = &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))];
    for (cost, parts, pay) in [
        ("{2}", TWO, "waterbend {2}"),
        ("{X}", X, "waterbend {X}"),
        ("{2}{R}", &[], "pay {2}{R}"),
        ("", ARTIFACT, "sacrifice an artifact"),
    ] {
        let cost = if cost.is_empty() {
            crate::ManaCost::NONE
        } else {
            mana(cost)
        };
        let option = CastingOption::Additional { cost, parts };
        assert_eq!(option.kind(), Some(CastingKind::Additional));
        assert!(!option.is_alternative());
        assert_eq!(
            render_casting_option(&PLAIN, FaceIx::FRONT, option).as_deref(),
            Some(format!("As an additional cost to cast this spell, you may {pay}.").as_str())
        );
    }
    assert_eq!(
        render_ability(&Ability::spell().effect(&INSTEAD)),
        "If this spell's additional cost was paid, draw a card."
    );
}

/// The Dragons of Tarkir bonus names the card revealed and the permanent controlled in one clause.
/// The same question on a face whose optional cost reveals nothing keeps that cost's own words.
#[test]
fn a_revealed_card_or_a_controlled_permanent_renders_as_one_clause() {
    use crate::effect::build::{exists, if_then, yours};
    use crate::{ManaCost, Subtype};
    const DRAGON: Filter = Filter::Subtype(Subtype::Dragon);
    static BONUS: Effect = if_then(
        Condition::Any(&[
            Condition::Paid(CastingKind::Additional),
            Condition::AsCast(&exists(&permanents(Filter::All(&[DRAGON, yours()])))),
        ]),
        &DRAW,
    );
    const fn with(parts: &'static [CostPart]) -> CastingOption {
        CastingOption::Additional {
            cost: ManaCost::NONE,
            parts,
        }
    }
    static REVEALS: CardDef = crate::definition::card(
        "Test",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .casting(&[with(&[CostPart::choose(&Objects::All {
                zone: Zone::Hand,
                filter: Filter::All(&[DRAGON, Filter::Whose(&Players::You)]),
            })])])
            .abilities(&[Ability::spell().effect(&BONUS)])],
    );
    static SACRIFICES: CardDef = crate::definition::card(
        "Test",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .casting(&[with(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])])
            .abilities(&[Ability::spell().effect(&BONUS)])],
    );
    assert_eq!(
        crate::render::render(&REVEALS),
        "As an additional cost to cast this spell, you may reveal a Dragon card from your hand.\n\
         If you revealed a Dragon card or controlled a Dragon as you cast this spell, draw a card."
    );
    assert_eq!(
        crate::render::render(&SACRIFICES),
        "As an additional cost to cast this spell, you may sacrifice an artifact.\n\
         If this spell's additional cost was paid or you controlled a Dragon as you cast this \
         spell, draw a card."
    );
}

/// Waterbending Lesson's "unless", The Unagi of Kyoshi Island's ward and Hama's permission.
#[test]
fn waterbending_in_a_resolution_renders_as_the_cards_say() {
    use crate::effect::build::{discard, unless};
    static DISCARD: Effect = discard(you(), 1);
    const TWO: Cost = Cost::of(mana("{2}"), &[CostPart::waterbend(2)]);
    const FOUR: Cost = Cost::of(mana("{4}"), &[CostPart::waterbend(4)]);
    static UNLESS: Effect = unless(&DISCARD, you(), TWO);
    static THEIRS: Effect = unless(&DISCARD, Players::ThatPlayer, TWO);
    static CARD: TargetSpec = TargetSpec::one(TargetKind::GraveyardCard, Filter::Any);
    static PERMIT: Effect = permit_cast(
        you(),
        target(),
        Duration::EndOfTurn,
        CastTerms::PLAIN
            .during_your_turn()
            .waterbending_mana_value(),
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&UNLESS)),
        "Discard a card unless you waterbend {2}."
    );
    let theirs = render_ability(&Ability::spell().effect(&THEIRS));
    assert!(theirs.ends_with(" waterbends {2}."), "{theirs}");
    assert_eq!(
        render_ability(&Ability::ward(FOUR)),
        "Ward\u{2014}Waterbend {4}."
    );
    let text = render_ability(&Ability::spell().target(&CARD).effect(&PERMIT));
    assert!(
        text.ends_with(
            " during your turn by waterbending {X} rather than paying its mana cost, where X is \
             its mana value."
        ),
        "{text}"
    );
}

/// Crashing Wave's "distribute three stun counters among any number of tapped creatures your
/// opponents control", and Secret of Bloodbending's control for one combat phase.
#[test]
fn distributing_and_controlling_render_as_the_cards_say() {
    const TAPPED: Filter = Filter::All(&[
        Filter::Tapped,
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]);
    static DISTRIBUTE: Effect = distribute_among(permanents(TAPPED), CounterKind::Stun, 3);
    static OPPONENT: TargetSpec = TargetSpec::opponent();
    static CONTROL: Effect = control_player_in_combat(target_player());
    assert_eq!(
        render_ability(&Ability::spell().effect(&DISTRIBUTE)),
        "Distribute three stun counters among any number of tapped creatures your opponents \
         control."
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&OPPONENT).effect(&CONTROL)),
        "You control target opponent during their next combat phase."
    );
}

/// Foggy Swamp Visions's "exile X target creature cards from graveyards. For each creature card
/// exiled this way, create a token that's a copy of it."
#[test]
fn copying_each_exiled_card_renders_as_the_card_says() {
    static CARDS: TargetSpec =
        TargetSpec::exactly_x(TargetKind::GraveyardCard, Filter::Types(Types::CREATURE));
    static STEPS: [Effect; 2] = [exile(target()), create_copy(you(), those())];
    static COPY: Effect = sequence(&STEPS);
    assert_eq!(
        render_ability(&Ability::spell().target(&CARDS).effect(&COPY)),
        "Exile X target creature cards from graveyards. For each creature card exiled this way, \
         create a token that's a copy of it."
    );
}

#[test]
fn a_permanent_played_this_way_entering_tapped_renders() {
    static CARD: TargetSpec = TargetSpec::one(TargetKind::GraveyardCard, Filter::Any);
    static PERMIT: Effect = permit_cast(
        you(),
        target(),
        Duration::EndOfTurn,
        CastTerms::PLAIN.played().permanents_entering_tapped(),
    );
    let text = render_ability(&Ability::spell().target(&CARD).effect(&PERMIT));
    assert!(
        text.ends_with(" this turn. If you do, it enters tapped."),
        "{text}"
    );
}

/// The control of a turn and the extra turn after it, as one instruction says them.
#[test]
fn a_control_with_an_extra_turn_renders_both_sentences() {
    static CONTROL: Effect = control_player_then_extra_turn(target_player());
    static ABILITY: Ability = Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&CONTROL);
    assert_eq!(
        render_ability(&ABILITY),
        "You gain control of target opponent during that player's next turn. After that turn, \
         that player takes an extra turn."
    );
}

/// Death Is Irrelevant's "assimilate target creature card from a graveyard" and Borg Cube's
/// "assimilate a creature card exiled with it. If you can't, exile up to one target creature."
#[test]
fn assimilate_renders_as_the_cards_say() {
    use crate::effect::build::{
        choose, creature, exile_linked, exiled_with_this, if_else, matching,
    };
    use crate::effect::{Amount, assimilate};

    static TARGET: Effect = assimilate(target());
    static CARD: TargetSpec = TargetSpec::graveyard_card(creature());
    const EXILED: Objects = matching(&exiled_with_this(), creature());
    static OR_ELSE: Effect = if_else(
        Condition::Compare(
            Amount::Count(&EXILED),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &sequence(&[
            choose(you(), EXILED, Prompt::new(Purpose::Look).most(1)),
            assimilate(those()),
        ]),
        &exile_linked(target()),
    );
    static CREATURE: TargetSpec = TargetSpec::up_to_one(TargetKind::Permanent, creature());
    assert_eq!(
        render_ability(&Ability::spell().target(&CARD).effect(&TARGET)),
        "Assimilate target creature card from a graveyard."
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&CREATURE).effect(&OR_ELSE)),
        "Assimilate a creature card exiled with it. If you can't, exile up to one target creature."
    );
}

/// The Best of Both Worlds's last chapter.
#[test]
fn what_an_object_assimilated_renders_as_the_borg_assimilated_with_it() {
    use crate::effect::build::{
        assimilated_with_this, exile, onto_battlefield, put_onto_battlefield,
    };

    static RETURNED: Effect = sequence(&[
        exile(assimilated_with_this()),
        put_onto_battlefield(&onto_battlefield(those())),
    ]);
    assert_eq!(
        render_ability(&Ability::chapter(3).effect(&RETURNED)),
        "III — Exile the Borg assimilated with this permanent, then return it to the battlefield \
         under its owner's control."
    );
}
