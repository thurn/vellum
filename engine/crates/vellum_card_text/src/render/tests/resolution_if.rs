//! Where the "if" of a trigger's effect stands: after the instruction when it is asked as the
//! ability resolves, and after the trigger event when it is the intervening one.

use crate::prelude::{
    Ability, Amount, Comparison, Condition, Players, Trigger, TurnStep, draw, gain_life, if_else,
    if_then, you,
};
use crate::render::render_ability;

const AHEAD: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::MoreThan,
    Amount::StartingLife(Players::You),
);

/// Cosmos Elixir's ability.
#[test]
fn a_resolving_if_follows_its_instruction() {
    static ELIXIR: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .effect(&if_else(AHEAD, &draw(you(), 1), &gain_life(you(), 2)));
    assert_eq!(
        render_ability(&ELIXIR),
        "At the beginning of your end step, draw a card if your life total is greater than \
         your starting life total. Otherwise, you gain 2 life."
    );
}

#[test]
fn an_intervening_if_follows_the_trigger_event() {
    static INTERVENING: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .only_if(&AHEAD)
        .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&INTERVENING),
        "At the beginning of your end step, if your life total is greater than your starting \
         life total, draw a card."
    );
}

#[test]
fn an_if_between_two_forms_of_one_instruction_stays_first() {
    static MORE: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .effect(&if_else(AHEAD, &gain_life(you(), 3), &gain_life(you(), 1)));
    assert!(render_ability(&MORE).starts_with("At the beginning of your end step, if "));
}

#[test]
fn a_spell_keeps_its_if_first() {
    static SPELL: Ability = Ability::spell().effect(&if_then(AHEAD, &draw(you(), 1)));
    assert!(render_ability(&SPELL).starts_with("If "));
}

#[test]
fn triggered_creature_power_comparison_trails_as_its_power() {
    use crate::prelude::{
        CounterKind, Filter, Objects, TriggerEvent, Types, add_counters, that_card, this,
    };
    static TRIGGER: Trigger = Trigger::of(
        TriggerEvent::Enters,
        crate::Subject::Another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    );
    static ABILITY: Ability = Ability::triggered(&TRIGGER).effect(&if_else(
        Condition::Compare(
            Amount::Power(Objects::TriggeredOn),
            Comparison::LessThan,
            Amount::Power(Objects::This),
        ),
        &add_counters(that_card(), CounterKind::PlusOne, 1),
        &add_counters(this(), CounterKind::PlusOne, 1),
    ));
    let rendered = render_ability(&ABILITY);
    assert_eq!(
        rendered,
        "Whenever another creature you control enters, put a +1/+1 counter on that creature if \
         its power is less than this permanent's power. Otherwise, put a +1/+1 counter on this \
         permanent."
    );
}

#[test]
fn return_to_battlefield_instead_of_hand_keeps_hand_first() {
    use crate::prelude::{
        Filter, Span, Tally, TargetKind, TargetSpec, Types, return_to_battlefield, return_to_hand,
        target,
    };
    static GRAVEYARD_CREATURE: TargetSpec = TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    );
    static ABILITY: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .target(&GRAVEYARD_CREATURE)
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &return_to_battlefield(target()),
            &return_to_hand(target()),
        ));
    assert_eq!(
        render_ability(&ABILITY),
        "At the beginning of your end step, return target creature card from your graveyard to \
         your hand. If you gained 7 or more life this turn, return that card to the battlefield \
         instead."
    );
}

#[test]
fn revealed_top_land_puts_onto_battlefield_for_optional_and_mandatory_if() {
    use crate::prelude::{
        Cost, Filter, PutOnto, Types, mana, may, onto_battlefield, put_onto_battlefield, reveal,
        scry, sequence, those, top_of_library,
    };
    static TAPPED: PutOnto = PutOnto {
        tapped: true,
        ..onto_battlefield(those())
    };
    static MANDATORY: Ability = Ability::activated(Cost::mana(mana("{4}"))).effect(&sequence(&[
        scry(you(), 1),
        reveal(top_of_library(&you(), 1)),
        if_else(
            Condition::Is(those(), Filter::Types(Types::LAND)),
            &put_onto_battlefield(&TAPPED),
            &draw(you(), 1),
        ),
    ]));
    static OPTIONAL: Ability = Ability::activated(Cost::mana(mana("{4}"))).effect(&sequence(&[
        reveal(top_of_library(&you(), 1)),
        if_then(
            Condition::Is(those(), Filter::Types(Types::LAND)),
            &may(you(), &put_onto_battlefield(&TAPPED)),
        ),
    ]));
    let mandatory = render_ability(&MANDATORY);
    assert!(
        mandatory.contains("If it's a land card, put it onto the battlefield tapped."),
        "{mandatory}"
    );
    let optional = render_ability(&OPTIONAL);
    assert!(
        optional.contains("If it's a land card, you may put it onto the battlefield tapped."),
        "{optional}"
    );
}

#[test]
fn station_pt_by_renders_on_own_line_and_charge_counter_stays_separate_sentence() {
    use crate::prelude::{
        CounterKind, Face, Filter, Keywords, LayerSpec, Modification, PtSigns, Types, add_counters,
        permanents, sequence, this, yours,
    };
    use crate::render::render;
    static ABILITIES: [Ability; 2] = [
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(8)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::ModifyPtBy {
                power: &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    yours(),
                ]))),
                toughness: &Amount::Fixed(0),
                signs: PtSigns::Plus,
            },
        ])),
    ];
    static FACES: [Face; 1] = [Face::EMPTY.types(Types::ARTIFACT).abilities(&ABILITIES)];
    static CHARGE: Ability =
        Ability::triggered(&Trigger::casts(you(), Filter::Types(Types::ARTIFACT))).effect(
            &sequence(&[draw(you(), 1), add_counters(this(), CounterKind::Charge, 1)]),
        );
    static PLUS_ONE: Ability =
        Ability::triggered(&Trigger::casts(you(), Filter::Types(Types::ARTIFACT))).effect(
            &sequence(&[
                draw(you(), 1),
                add_counters(this(), CounterKind::PlusOne, 1),
            ]),
        );
    let rendered = render(&super::one_face("Test Craft", &FACES));
    assert!(
        rendered.contains("12+ | Flying\nThis artifact gets +1/+0 for each artifact you control."),
        "{rendered}"
    );
    assert_eq!(
        render_ability(&CHARGE),
        "Whenever you cast an artifact spell, draw a card. Put a charge counter on this permanent."
    );
    assert_eq!(
        render_ability(&PLUS_ONE),
        "Whenever you cast an artifact spell, draw a card and put a +1/+1 counter on this permanent."
    );
}

/// Jason Bright, Glowing Prophet's condition, on a trigger event that says "dies".
#[test]
fn a_dead_creatures_power_was_different_from_its_base_power() {
    use crate::prelude::{Objects, creature};
    static TRIGGER: Trigger = Trigger::of(
        crate::TriggerEvent::Dies,
        crate::Subject::Another(creature()),
    );
    static ABILITY: Ability = Ability::triggered(&TRIGGER)
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Power(Objects::TriggeredOn),
            Comparison::Equal,
            Amount::BasePower(Objects::TriggeredOn),
        )))
        .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever another creature dies, if its power was different from its base power, draw a \
         card."
    );
}
