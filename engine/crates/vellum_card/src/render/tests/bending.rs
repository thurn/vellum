//! Airbend, the bending acts, waterbending {X} and an additional cost no keyword names, in the
//! words of the cards that have them.

use crate::effect::build::{
    airbend, draw, exile, for_each_player, may_choose, permit_cast, sequence, starting_with_you,
    target, that_player, those, you,
};
use crate::filter::Filter;
use crate::render::{render_ability, render_casting_option};
use crate::trigger::{Act, Acts, CastNumber};
use crate::{
    Ability, CardDef, CastTerms, CastingKind, CastingOption, Comparison, Condition, Cost, CostPart,
    Duration, Effect, Face, FaceIx, Objects, Players, Prompt, Purpose, Stat, StatValue, TargetKind,
    TargetSpec, Trigger, Types, Zone, mana,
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

/// Waterbending Lesson's "unless", The Unagi of Kyoshi Island's ward and Hama's permission.
#[test]
fn waterbending_in_a_resolution_renders_as_the_cards_say() {
    use crate::effect::build::{discard, unless};
    static DISCARD: Effect = discard(you(), 1);
    const TWO: Cost = Cost::of(mana("{2}"), &[CostPart::waterbend(2)]);
    static UNLESS: Effect = unless(&DISCARD, you(), TWO);
    static THEIRS: Effect = unless(&DISCARD, Players::ThatPlayer, TWO);
    assert_eq!(
        render_ability(&Ability::spell().effect(&UNLESS)),
        "Discard a card unless you waterbend {2}."
    );
    let theirs = render_ability(&Ability::spell().effect(&THEIRS));
    assert!(theirs.ends_with(" waterbends {2}."), "{theirs}");
    assert_eq!(
        render_ability(&Ability::ward(Cost::of(
            mana("{4}"),
            &[CostPart::waterbend(4)]
        ))),
        "Ward\u{2014}Waterbend {4}."
    );
    static CARD: TargetSpec = TargetSpec::one(TargetKind::GraveyardCard, Filter::Any);
    static PERMIT: Effect = permit_cast(
        you(),
        target(),
        Duration::EndOfTurn,
        CastTerms::PLAIN
            .during_your_turn()
            .waterbending_mana_value(),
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
