use super::*;
use crate::CastingOption;
use crate::continuous::Duration;
use crate::cost::{CastingKind, Cost, CostPart};
use crate::effect::build::taken_into_hand;
use crate::effect::build::{
    add_mana, carried_object, counter_and_exile, counter_to_top_of_library, deal_damage_to,
    deal_damage_to_any_target, delay, delay_with, destroy, discard, draw, exile, explore, fateseal,
    for_each_object, for_each_player, get_emblem, if_then, may_cast_free, put_back, reflexive,
    reflexive_always, return_to_battlefield, search, sequence, shuffle_into, target, target_player,
    that_card, that_player, those, unless, unless_pays, untap_up_to, you,
};
use crate::effect::{Found, LibraryOrder, LibraryRest, Players};
use crate::ids::TurnStep;
use crate::index::ExceptIx;
use crate::mana::mana;
use crate::mana::{ManaColor, ManaCost, ManaSet};
use crate::target::TargetSpec;
use crate::trigger::Trigger;
use crate::{Governed, RuleChange, Types, When};

const A_CREATURE: TargetSpec = TargetSpec::one(TargetKind::Permanent, Filter::Any);
const A_PLAYER: TargetSpec = TargetSpec::one(TargetKind::Player, Filter::Any);

/// What the check says of a one-faced card with these abilities.
fn checked(abilities: &'static [Ability]) -> Checked {
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(abilities)));
    CardDef {
        name: "Test",
        shape: crate::definition::Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

#[test]
fn the_number_of_faces_must_match_the_printed_shape() {
    use crate::definition::Shape;

    const FLIP_FACES: &[Face] = &[
        Face::EMPTY,
        Face::EMPTY.for_shape(Shape::Flip, crate::FaceIx::BACK),
    ];

    let define = |shape, faces| CardDef {
        name: "Test",
        shape,
        faces,
        tokens: &[],
    };
    let one = &[Face::EMPTY];
    let two = &[Face::EMPTY, Face::EMPTY];
    assert_eq!(
        define(Shape::Single, &[]).check(),
        Err(Malformed::ExpectedOneFace)
    );
    assert_eq!(
        define(Shape::Single, two).check(),
        Err(Malformed::ExpectedOneFace)
    );
    assert_eq!(
        define(Shape::Flip, one).check(),
        Err(Malformed::ExpectedTwoFaces)
    );
    assert_eq!(define(Shape::Flip, two).check(), Err(Malformed::FaceUse));
    assert_eq!(define(Shape::Flip, FLIP_FACES).check(), Ok(()));
    assert_eq!(
        define(
            Shape::Meld {
                with: "Partner",
                into: "Result"
            },
            one
        )
        .check(),
        Ok(())
    );
}

#[test]
fn a_target_the_ability_does_not_have_is_refused() {
    const NO_TARGET: &[Ability] = &[Ability::spell().effect(&destroy(target()))];
    const A_PLAYER_DESTROYED: &[Ability] = &[Ability::spell()
        .targeting(&[A_PLAYER])
        .effect(&destroy(target()))];
    const A_CREATURE_DRAWS: &[Ability] = &[Ability::spell()
        .targeting(&[A_CREATURE])
        .effect(&draw(target_player(), 1))];
    const WELL_FORMED: &[Ability] =
        &[Ability::spell()
            .targeting(&[A_CREATURE, A_PLAYER])
            .effect(&Effect::Sequence(&[
                destroy(target()),
                draw(Players::Target(SpecIx::new(1)), 1),
            ]))];
    assert_eq!(checked(NO_TARGET), Err(Malformed::Target));
    assert_eq!(checked(A_PLAYER_DESTROYED), Err(Malformed::Target));
    assert_eq!(checked(A_CREATURE_DRAWS), Err(Malformed::Target));
    assert_eq!(checked(WELL_FORMED), Ok(()));
}

/// Damage to "any target" reads the one target as a player and as a permanent, which a spec
/// for a permanent or a player allows and a spec for only one of the two does not.
#[test]
fn damage_to_any_target_needs_a_target_that_may_be_either() {
    const ANY: &[Ability] = &[Ability::spell()
        .targeting(&[TargetSpec::any_target()])
        .effect(&deal_damage_to_any_target(3))];
    const ONLY_A_CREATURE: &[Ability] = &[Ability::spell()
        .targeting(&[A_CREATURE])
        .effect(&deal_damage_to_any_target(3))];
    const ONLY_A_PLAYER: &[Ability] = &[Ability::spell()
        .targeting(&[A_PLAYER])
        .effect(&deal_damage_to_any_target(3))];
    assert_eq!(checked(ANY), Ok(()));
    assert_eq!(checked(ONLY_A_CREATURE), Err(Malformed::Target));
    assert_eq!(checked(ONLY_A_PLAYER), Err(Malformed::Target));
}

#[test]
fn that_player_outside_a_for_each_player_is_refused() {
    const OUTSIDE: &[Ability] = &[Ability::spell().effect(&draw(that_player(), 1))];
    const INSIDE: &[Ability] = &[Ability::spell().effect(&for_each_player(
        Players::EachPlayer,
        &draw(that_player(), 1),
    ))];
    assert_eq!(checked(OUTSIDE), Err(Malformed::ThatPlayer));
    assert_eq!(checked(INSIDE), Ok(()));
}

/// "The card" names the one object a "for each of those cards" is being done for, and
/// nothing outside one.
#[test]
fn each_outside_a_for_each_object_is_refused() {
    const OUTSIDE: &[Ability] = &[Ability::spell().effect(&exile(Objects::Each))];
    const INSIDE: &[Ability] = &[Ability::spell()
        .target(&A_CREATURE)
        .effect(&for_each_object(target(), &exile(Objects::Each)))];
    assert_eq!(checked(OUTSIDE), Err(Malformed::Each));
    assert_eq!(checked(INSIDE), Ok(()));
}

#[test]
fn that_player_can_refer_to_the_combat_damage_recipient() {
    const DAMAGE_TO_A_PLAYER: &[Ability] =
        &[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&draw(that_player(), 1)),
        ];
    const DAMAGE: &[Ability] =
        &[Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&draw(that_player(), 1))];
    assert_eq!(checked(DAMAGE_TO_A_PLAYER), Ok(()));
    assert_eq!(checked(DAMAGE), Err(Malformed::ThatPlayer));
}

#[test]
fn a_cost_the_face_cannot_be_cast_with_is_refused() {
    const KICKED: &[Ability] = &[Ability::spell().effect(&if_then(
        Condition::Paid(CastingKind::Kicker),
        &draw(you(), 1),
    ))];
    // Offspring's own ability, on a face that does not list its cost.
    const OFFSPRING: &[Ability] = &[Ability::offspring()];
    assert_eq!(checked(KICKED), Err(Malformed::Paid));
    assert_eq!(checked(OFFSPRING), Err(Malformed::Paid));
}

#[test]
fn second_kicker_and_excess_kickers_are_checked() {
    // SecondKicker requires at least two kicker options, and more than two kickers are refused.
    const SECOND_KICKER: &[Ability] = &[Ability::spell().effect(&if_then(
        Condition::Paid(CastingKind::SecondKicker),
        &draw(you(), 1),
    ))];
    const ONE_KICKER: &[CastingOption] = &[CastingOption::Kicker {
        cost: ManaCost::generic(1),
        min_x: 0,
        parts: &[],
    }];
    const TWO_KICKERS: &[CastingOption] = &[
        CastingOption::Kicker {
            cost: ManaCost::generic(1),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: ManaCost::generic(2),
            min_x: 0,
            parts: &[],
        },
    ];
    const THREE_KICKERS: &[CastingOption] = &[
        CastingOption::Kicker {
            cost: ManaCost::generic(1),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: ManaCost::generic(2),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: ManaCost::generic(3),
            min_x: 0,
            parts: &[],
        },
    ];
    const ONE_KICKER_FACE: &[Face] = &[Face::EMPTY
        .types(crate::Types::SORCERY)
        .casting(ONE_KICKER)
        .abilities(SECOND_KICKER)];
    const TWO_KICKERS_FACE: &[Face] = &[Face::EMPTY
        .types(crate::Types::SORCERY)
        .casting(TWO_KICKERS)
        .abilities(SECOND_KICKER)];
    const THREE_KICKERS_FACE: &[Face] = &[Face::EMPTY
        .types(crate::Types::SORCERY)
        .casting(THREE_KICKERS)];
    let check_faces = |faces: &'static [Face]| {
        CardDef {
            name: "Test",
            shape: Shape::Single,
            faces,
            tokens: &[],
        }
        .check()
    };
    assert_eq!(check_faces(ONE_KICKER_FACE), Err(Malformed::Paid));
    assert_eq!(check_faces(TWO_KICKERS_FACE), Ok(()));
    assert_eq!(check_faces(THREE_KICKERS_FACE), Err(Malformed::Paid));
}

#[test]
fn a_grant_the_face_does_not_list_is_refused() {
    const GRANTS: &[Ability] = &[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::grant(0)],
    })];
    assert_eq!(checked(GRANTS), Err(Malformed::Grant));
}

/// A form is a power and toughness and then keywords, and a choice has two of them or more.
#[test]
fn a_form_that_is_no_creature_to_become_is_refused() {
    use crate::{CopyChange, CopyException, Keywords, Replacement};
    const PT: CopyException = CopyException(&[
        CopyChange::PowerToughness(3, 3),
        CopyChange::AddKeywords(Keywords::FLYING),
    ]);
    const KEYWORD: CopyException = CopyException(&[CopyChange::AddKeywords(Keywords::FLYING)]);
    const ONE_FORM: &[Ability] = &[Ability::replacing(&ONE)];
    const TWO_FORMS: &[Ability] = &[Ability::replacing(&TWO)];
    const ONE: Replacement = Replacement::enters_as_form(&[ExceptIx::new(0)]);
    const TWO: Replacement = Replacement::enters_as_form(&[ExceptIx::new(0), ExceptIx::new(1)]);
    let becomes = |abilities, excepts: &'static [CopyException]| {
        let face: &'static Face =
            Box::leak(Box::new(Face::EMPTY.abilities(abilities).excepts(excepts)));
        CardDef {
            name: "Test",
            shape: crate::definition::Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check()
    };
    assert_eq!(becomes(TWO_FORMS, &[PT, PT]), Ok(()));
    assert_eq!(becomes(ONE_FORM, &[PT, PT]), Err(Malformed::Copy));
    assert_eq!(becomes(TWO_FORMS, &[PT]), Err(Malformed::Copy));
    assert_eq!(becomes(TWO_FORMS, &[PT, KEYWORD]), Err(Malformed::Copy));
}

#[test]
fn a_copy_with_an_exception_its_face_does_not_list_is_refused() {
    const EXCEPTED: Effect = Effect::CreateCopies {
        player: you(),
        of: Objects::This,
        count: Amount::Fixed(1),
        except: Some(ExceptIx::new(0)),
        arrival: &crate::Arrival::NONE,
    };
    const COPY: &[Ability] = &[Ability::spell().effect(&EXCEPTED)];
    assert_eq!(checked(COPY), Err(Malformed::Copy));
}

#[test]
fn mana_added_outside_a_mana_ability_is_refused() {
    const RITUAL: &[Ability] =
        &[Ability::spell().effect(&add_mana(you(), ManaSet::one(ManaColor::Black)))];
    const TRIGGER: &[Ability] = &[Ability::triggered(&Trigger::ENTERS)
        .effect(&add_mana(you(), ManaSet::one(ManaColor::Green)))];
    const LAND: &[Ability] = &[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))];
    assert_eq!(checked(RITUAL), Err(Malformed::AddMana));
    assert_eq!(checked(TRIGGER), Err(Malformed::AddMana));
    assert!(Malformed::AddMana.says().contains("add_mana_of_kind"));
    assert_eq!(checked(LAND), Ok(()));
}

#[test]
fn a_countered_spell_is_put_only_into_exile_a_library_or_a_hand() {
    const A_SPELL: TargetSpec = TargetSpec::one(TargetKind::Spell, Filter::Any);
    const REMAND: &[Ability] =
        &[Ability::spell()
            .targeting(&[A_SPELL])
            .effect(&Effect::CounterInto {
                spells: target(),
                zone: Zone::Hand,
            })];
    const ANYWHERE_ELSE: &[Ability] =
        &[Ability::spell()
            .targeting(&[A_SPELL])
            .effect(&Effect::CounterInto {
                spells: target(),
                zone: Zone::Battlefield,
            })];
    const DISSIPATE: &[Ability] = &[Ability::spell()
        .targeting(&[A_SPELL])
        .effect(&counter_and_exile(target()))];
    const MEMORY_LAPSE: &[Ability] = &[Ability::spell()
        .targeting(&[A_SPELL])
        .effect(&counter_to_top_of_library(target()))];
    assert_eq!(checked(ANYWHERE_ELSE), Err(Malformed::Countered));
    assert_eq!(checked(REMAND), Ok(()));
    assert_eq!(checked(DISSIPATE), Ok(()));
    assert_eq!(checked(MEMORY_LAPSE), Ok(()));
}

#[test]
fn a_delay_of_no_delayed_trigger_of_the_face_is_refused() {
    const AT_THE_NEXT_END_STEP: Ability =
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&draw(you(), 1));
    const PAST_THE_END: &[Ability] = &[Ability::spell().effect(&delay(1))];
    const ITSELF: &[Ability] = &[Ability::spell().effect(&delay(0)), AT_THE_NEXT_END_STEP];
    const PRINTED: &[Ability] = &[
        Ability::spell().effect(&delay(1)),
        Ability::triggered(&Trigger::ENTERS).effect(&draw(you(), 1)),
    ];
    const WELL_FORMED: &[Ability] = &[Ability::spell().effect(&delay(1)), AT_THE_NEXT_END_STEP];
    for abilities in [PAST_THE_END, ITSELF, PRINTED] {
        assert_eq!(checked(abilities), Err(Malformed::Delayed));
    }
    assert_eq!(checked(WELL_FORMED), Ok(()));
}

/// "Destroy that creature at end of combat": the delayed ability has no object it triggered
/// on, only the one its creator carries to it.
#[test]
fn a_delayed_step_ability_names_no_triggered_on_object() {
    const DAMAGE: Ability = Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
        .effect(&delay_with(1, Objects::TriggeredOn));
    const AT_END: Trigger = Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next();
    const FORGOTTEN: &[Ability] = &[
        DAMAGE,
        Ability::triggered(&AT_END).effect(&destroy(that_card())),
    ];
    const CARRIED: &[Ability] = &[
        DAMAGE,
        Ability::triggered(&AT_END).effect(&destroy(carried_object())),
    ];
    assert_eq!(checked(FORGOTTEN), Err(Malformed::TriggeredOn));
    assert_eq!(checked(CARRIED), Ok(()));
}

/// "Exile target creature. When a creature is exiled this way, draw a card": an
/// `Effect::Reflexive` names a `Trigger::REFLEXIVE` ability of its face, and no
/// `Effect::Delay` names one.
#[test]
fn a_reflexive_ability_is_one_of_the_face_written_as_reflexive() {
    const DRAW: Ability = Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1));
    const EXILED: Condition = Condition::Is(those(), Filter::Types(crate::Types::CREATURE));
    const EXILE: Ability = Ability::spell()
        .targeting(&[A_CREATURE])
        .effect(&sequence(&[exile(target()), reflexive(EXILED, 1)]));
    const WELL_FORMED: &[Ability] = &[EXILE, DRAW];
    const ALWAYS: &[Ability] = &[Ability::spell().effect(&reflexive_always(1)), DRAW];
    const DELAYED: &[Ability] = &[
        EXILE,
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&draw(you(), 1)),
    ];
    const PAST_THE_END: &[Ability] = &[EXILE];
    const DELAY_OF_IT: &[Ability] = &[Ability::spell().effect(&delay(1)), DRAW];
    assert_eq!(checked(WELL_FORMED), Ok(()));
    assert_eq!(checked(ALWAYS), Ok(()));
    for abilities in [DELAYED, PAST_THE_END, DELAY_OF_IT] {
        assert_eq!(checked(abilities), Err(Malformed::Delayed));
    }
}

#[test]
fn a_delay_carries_one_object_into_a_delayed_ability_only() {
    const RETURN_IT: Ability =
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object()));
    const FLICKER: &[Ability] = &[
        Ability::spell()
            .targeting(&[A_CREATURE])
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        RETURN_IT,
    ];
    const A_SET: &[Ability] = &[
        Ability::spell().effect(&delay_with(1, Objects::ExiledWithThis)),
        RETURN_IT,
    ];
    // The permanents a filter names now are carried; the cards in a graveyard are not.
    const THOSE_PERMANENTS: &[Ability] = &[
        Ability::spell().effect(&delay_with(
            1,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
        )),
        RETURN_IT,
    ];
    const A_GRAVEYARD: &[Ability] = &[
        Ability::spell().effect(&delay_with(
            1,
            Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Types(Types::CREATURE),
            },
        )),
        RETURN_IT,
    ];
    const NOT_DELAYED: &[Ability] =
        &[Ability::triggered(&Trigger::ENTERS).effect(&return_to_battlefield(carried_object()))];
    // "Return that card and the sacrificed card", as one ability; no other pair with a target.
    const WITH_THE_SACRIFICED: &[Ability] = &[
        Ability::spell()
            .targeting(&[A_CREATURE])
            .effect(&delay_with(
                1,
                Objects::And(&target(), &Objects::Paid(crate::CostAction::Sacrifice)),
            )),
        RETURN_IT,
    ];
    const WITH_THIS: &[Ability] = &[
        Ability::spell()
            .targeting(&[A_CREATURE])
            .effect(&delay_with(1, Objects::And(&target(), &Objects::This))),
        RETURN_IT,
    ];
    assert_eq!(checked(FLICKER), Ok(()));
    assert_eq!(checked(WITH_THE_SACRIFICED), Ok(()));
    assert_eq!(checked(WITH_THIS), Err(Malformed::Delayed));
    assert_eq!(checked(A_SET), Err(Malformed::Delayed));
    assert_eq!(checked(NOT_DELAYED), Err(Malformed::Carried));
    assert_eq!(checked(THOSE_PERMANENTS), Ok(()));
    assert_eq!(checked(A_GRAVEYARD), Err(Malformed::Delayed));
}

#[test]
fn a_cost_the_engine_cannot_take_as_an_effect_resolves_is_refused() {
    const TWO_PERMANENTS: &[Ability] = &[Ability::spell().effect(&unless(
        &draw(you(), 1),
        you(),
        Cost::of_parts(&[CostPart::sacrifice_n(Filter::Any, 2)]),
    ))];
    const MANA_AND_A_CARD: &[Ability] = &[Ability::spell().effect(&unless(
        &draw(you(), 1),
        you(),
        Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]),
    ))];
    const MANA: &[Ability] =
        &[Ability::spell().effect(&unless_pays(&draw(you(), 1), you(), mana("{1}")))];
    const A_CARD: &[Ability] = &[Ability::spell().effect(&unless(
        &discard(you(), 2),
        you(),
        Cost::of_parts(&[CostPart::discard(Filter::Any)]),
    ))];
    const ONE_PERMANENT: &[Ability] = &[Ability::spell().effect(&unless(
        &draw(you(), 1),
        you(),
        Cost::of_parts(&[CostPart::sacrifice(Filter::Any)]),
    ))];
    assert_eq!(checked(TWO_PERMANENTS), Err(Malformed::Cost));
    assert_eq!(checked(MANA_AND_A_CARD), Err(Malformed::Cost));
    assert_eq!(checked(MANA), Ok(()));
    assert_eq!(checked(A_CARD), Ok(()));
    assert_eq!(checked(ONE_PERMANENT), Ok(()));
}

/// Only a resolving effect can count spells from when it begins, and only for its controller.
#[test]
fn a_number_of_further_spells_is_for_a_resolving_effect_of_yours() {
    const fn more(players: Players) -> RuleChange {
        RuleChange {
            players,
            what: Governed::MoreSpellsThisTurn(1),
            when: When::Never,
        }
    }
    const fn this_turn(rule: &'static RuleChange) -> Effect {
        Effect::ChangeRule {
            rule,
            duration: crate::Duration::EndOfTurn,
        }
    }
    const YOURS: &[Ability] = &[Ability::spell().effect(&this_turn(&more(Players::You)))];
    const THEIRS: &[Ability] = &[Ability::spell().effect(&this_turn(&more(Players::EachOpponent)))];
    const STATIC: &[Ability] = &[Ability::rule_change(&more(Players::You))];
    assert_eq!(checked(YOURS), Ok(()));
    assert_eq!(checked(THEIRS), Err(Malformed::Rules));
    assert_eq!(checked(STATIC), Err(Malformed::Rules));
}

/// No placement of counters reaches zero of them, so a trigger on that number is refused.
#[test]
fn a_number_of_counters_to_reach_is_at_least_one() {
    const fn reaches(threshold: u8) -> Trigger {
        Trigger::counter_threshold(crate::CounterKind::Hour, threshold, crate::Subject::This)
    }
    const TWELFTH: &[Ability] = &[Ability::triggered(&reaches(12)).effect(&draw(you(), 1))];
    const NONE: &[Ability] = &[Ability::triggered(&reaches(0)).effect(&draw(you(), 1))];
    assert_eq!(checked(TWELFTH), Ok(()));
    assert_eq!(checked(NONE), Err(Malformed::CounterThreshold));
}

/// A spell cap the engine cannot count is refused: it would otherwise cap the wrong spells.
#[test]
fn a_spell_cap_the_engine_cannot_count_is_refused() {
    const fn cap(spells: Filter, limit: u8) -> RuleChange {
        RuleChange {
            players: Players::EachPlayer,
            what: Governed::SpellCap { spells, limit },
            when: When::Never,
        }
    }
    const NONCREATURE: Filter = Filter::Not(&Filter::Types(Types::CREATURE));
    const NON_PHYREXIAN: Filter = Filter::Not(&Filter::Subtype(crate::Subtype::Phyrexian));
    const ONE_NONCREATURE: &[Ability] = &[Ability::rule_change(&cap(NONCREATURE, 1))];
    const ONE_NON_PHYREXIAN: &[Ability] = &[Ability::rule_change(&cap(NON_PHYREXIAN, 1))];
    const TWO_ELVES: &[Ability] = &[Ability::rule_change(&cap(
        Filter::Subtype(crate::Subtype::Elf),
        2,
    ))];
    const TWO_NONCREATURE: &[Ability] = &[Ability::rule_change(&cap(NONCREATURE, 2))];
    const NONARTIFACT: Filter = Filter::Not(&Filter::Types(Types::ARTIFACT));
    const ONE_NONARTIFACT: &[Ability] = &[Ability::rule_change(&cap(NONARTIFACT, 1))];
    const ONE_INSTANT: &[Ability] = &[Ability::rule_change(&cap(Filter::Types(Types::INSTANT), 1))];
    const TWO_SPELLS: &[Ability] = &[Ability::rule_change(&cap(Filter::Any, 2))];
    assert_eq!(checked(ONE_NONCREATURE), Ok(()));
    assert_eq!(checked(ONE_NON_PHYREXIAN), Ok(()));
    assert_eq!(checked(TWO_ELVES), Ok(()));
    assert_eq!(checked(TWO_SPELLS), Ok(()));
    assert_eq!(checked(TWO_NONCREATURE), Ok(()));
    assert_eq!(checked(ONE_NONARTIFACT), Ok(()));
    assert_eq!(checked(ONE_INSTANT), Err(Malformed::SpellCap));
}

/// The operands of the entries a card port added are walked as any other's.
#[test]
fn the_operands_of_every_entry_are_checked() {
    const DAMAGE: &[Ability] = &[Ability::spell().effect(&deal_damage_to(target_player(), 3))];
    const EXPLORE: &[Ability] = &[Ability::spell().effect(&explore(target()))];
    const CAST: &[Ability] = &[Ability::spell().effect(&may_cast_free(you(), target()))];
    const MOST: &[Ability] = &[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Most(target_player(), &Amount::Life(you())),
    })];
    const A_TOKEN: &[Ability] = &[Ability::spell().effect(&if_then(
        Condition::Not(&Condition::Token(target())),
        &draw(you(), 1),
    ))];
    const UNTAP: &[Ability] = &[Ability::spell().effect(&untap_up_to(you(), 2, target()))];
    const CARRYING: &[Ability] = &[
        Ability::spell().effect(&Effect::Delay {
            ability: crate::index::AbilityIx::new(1),
            carrying: Some(Amount::ManaValue(target())),
            object: None,
            player: None,
        }),
        Ability::triggered(&Trigger::main_phase(you()).next()).effect(&draw(you(), 1)),
    ];
    const EMBLEM: CardDef = crate::definition::card("Test Emblem", &[Face::EMPTY]);
    const EMBLEM_FOR: &[Ability] =
        &[Ability::spell().effect(&get_emblem(target_player(), &EMBLEM))];
    const PUT_BACK: &[Ability] = &[Ability::spell().effect(&put_back(target_player(), 2))];
    const SHUFFLE: &[Ability] = &[Ability::spell().effect(&shuffle_into(you(), target()))];
    const CARDS_IN: &[Ability] = &[Ability::spell().effect(&destroy(Objects::CardsIn {
        players: &target_player(),
        zones: &[Zone::Hand],
    }))];
    const DIG: &[Ability] = &[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::ManaValue(target()),
        take: taken_into_hand(1),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })];
    const FATESEAL: &[Ability] = &[Ability::spell().effect(&fateseal(you(), target_player()))];
    const SEARCH: &[Ability] =
        &[Ability::spell().effect(&search(target_player(), Filter::Any, Found::RevealToHand))];
    const THOSE_OF: &[Ability] = &[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::ThoseOf(target_player()),
    })];
    for abilities in [
        DAMAGE, EXPLORE, CAST, MOST, A_TOKEN, UNTAP, CARRYING, EMBLEM_FOR, PUT_BACK, SHUFFLE,
        CARDS_IN, DIG, FATESEAL, SEARCH, THOSE_OF,
    ] {
        assert_eq!(checked(abilities), Err(Malformed::Target));
    }
}

/// What this port's entries can say that no game could carry out.
#[test]
fn what_the_port_entries_cannot_mean_is_refused() {
    use crate::effect::CastTerms;
    use crate::effect::build::{
        add_mana_of_kind, carried, choose, exile, look_at, permit_cast, that_card,
    };
    use crate::prompt::{Prompt, Purpose};
    // "That card", of an ability nothing triggered, and of one something did.
    const THAT: &[Ability] = &[Ability::spell().effect(&exile(that_card()))];
    const DISCARDED: &[Ability] =
        &[Ability::triggered(&Trigger::discards(you())).effect(&exile(that_card()))];
    // A number no effect settled for it.
    const UNCARRIED: &[Ability] = &[Ability::triggered(&Trigger::main_phase(you()))
        .effect(&add_mana_of_kind(you(), ManaColor::Colorless, carried()))];
    // A choice the interpreter cannot ask: two objects, or no object at all.
    const TWO: &[Ability] = &[Ability::spell().effect(&choose(
        you(),
        Objects::ExiledWithThis,
        Prompt::new(Purpose::Choose).most(2),
    ))];
    // A hidden pick from a hand may take two, one at a time (Tooth and Nail).
    const TWO_HIDDEN: &[Ability] = &[Ability::spell().effect(&crate::prelude::may_choose_hidden(
        you(),
        crate::prelude::cards_in(crate::Zone::Hand, &you(), Filter::Any),
        Prompt::new(Purpose::Look).most(2),
    ))];
    const YES_OR_NO: &[Ability] = &[Ability::spell().effect(&choose(
        you(),
        Objects::ExiledWithThis,
        Prompt::new(Purpose::May).most(1),
    ))];
    // Exile is shared and cannot be read through this expression.
    const SHARED: &[Ability] = &[Ability::spell().effect(&look_at(
        you(),
        Objects::InZoneOf {
            zone: Zone::Exile,
            players: &you(),
            filter: Filter::Any,
        },
    ))];
    // "Until your next turn, you may cast it", as Memory Vessel says of each card it exiles.
    const A_ROUND: &[Ability] = &[Ability::spell()
        .targeting(&[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)])
        .effect(&permit_cast(
            you(),
            target(),
            Duration::UntilYourNextTurn,
            CastTerms::PLAIN,
        ))];
    assert_eq!(checked(THAT), Err(Malformed::TriggeredOn));
    assert_eq!(checked(DISCARDED), Ok(()));
    assert_eq!(checked(UNCARRIED), Err(Malformed::Carried));
    assert_eq!(checked(TWO), Err(Malformed::Chosen));
    assert_eq!(checked(TWO_HIDDEN), Ok(()));
    assert_eq!(checked(YES_OR_NO), Err(Malformed::Chosen));
    assert_eq!(checked(SHARED), Err(Malformed::ZoneOf));
    assert_eq!(checked(A_ROUND), Ok(()));
}

/// A cast may appear anywhere in an effect that names at most one rule change.
#[test]
fn what_an_effect_as_a_whole_cannot_mean_is_refused() {
    use crate::CastTerms;
    use crate::continuous::{Governed, RuleChange, When};
    use crate::effect::build::{cards_in, change_rule, may_cast_on, sequence, those};
    use crate::filter::stat::mana_value_at_most;
    static AS_INSTANT: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::ActivateLoyaltyAbilities(Objects::This),
        when: When::AsInstant,
    };
    const CAST: Effect = may_cast_free(you(), those());
    const CAST_THEN_DRAW: &[Ability] =
        &[Ability::spell().effect(&sequence(&[CAST, draw(you(), 1)]))];
    const DRAW_THEN_CAST: &[Ability] =
        &[Ability::spell().effect(&sequence(&[draw(you(), 1), if_then(Condition::Did, &CAST)]))];
    const EACH_CASTS: &[Ability] = &[Ability::spell().effect(&for_each_player(
        Players::EachPlayer,
        &may_cast_free(Players::ThatPlayer, those()),
    ))];
    const MULTIPLE_PLAYERS: &[Ability] =
        &[Ability::spell().effect(&may_cast_free(Players::EachPlayer, those()))];
    const BY_CARD: &[Ability] = &[Ability::spell().effect(&may_cast_free(
        you(),
        cards_in(Zone::Hand, &you(), mana_value_at_most(2)),
    ))];
    const BY_SPELL: &[Ability] = &[Ability::spell().effect(&may_cast_on(
        you(),
        cards_in(Zone::Hand, &you(), Filter::Any),
        &const { CastTerms::FREE.spells(const { &mana_value_at_most(2) }) },
    ))];
    const RULE: Effect = change_rule(&AS_INSTANT, Duration::EndOfTurn);
    const ONE_RULE: &[Ability] = &[Ability::spell().effect(&sequence(&[draw(you(), 1), RULE]))];
    const TWO_RULES: &[Ability] = &[Ability::spell().effect(&sequence(&[RULE, RULE]))];
    assert_eq!(checked(CAST_THEN_DRAW), Ok(()));
    assert_eq!(checked(DRAW_THEN_CAST), Ok(()));
    assert_eq!(checked(EACH_CASTS), Ok(()));
    assert_eq!(checked(MULTIPLE_PLAYERS), Err(Malformed::CastPlayer));
    assert_eq!(checked(ONE_RULE), Ok(()));
    assert_eq!(checked(TWO_RULES), Ok(()));
    assert_eq!(checked(BY_CARD), Err(Malformed::CastLimitOnCard));
    assert_eq!(checked(BY_SPELL), Ok(()));
}

/// What an object was is asked only where the interpreter keeps it (CR 608.2h): a moved
/// target's controller and numbers, and the controllers of what the instruction before moved.
#[test]
fn what_a_moved_object_was_is_refused_where_it_is_not_kept() {
    use crate::effect::build::{
        controller_of, exile, gain_life, its_controller, lose_life, sacrifice, sequence, this,
        those,
    };
    const fn spell(effect: &'static Effect) -> [Ability; 1] {
        [Ability::spell().targeting(&[A_CREATURE]).effect(effect)]
    }
    const IS_A_CREATURE: Condition = Condition::Is(target(), Filter::Any);
    const DRAW_IF_IT_IS: Effect = if_then(IS_A_CREATURE, &draw(you(), 1));
    const ASKED_BEFORE: &[Ability] = &spell(&sequence(&[DRAW_IF_IT_IS, destroy(target())]));
    const ASKED_AFTER: &[Ability] = &spell(&sequence(&[destroy(target()), DRAW_IF_IT_IS]));
    // One way through the effect moved it.
    const ASKED_AFTER_A_BRANCH: &[Ability] = &spell(&sequence(&[
        if_then(Condition::Did, &exile(target())),
        DRAW_IF_IT_IS,
    ]));
    // The second player's turn at it comes after the first's moved it.
    const ASKED_BY_EACH: &[Ability] = &spell(&for_each_player(
        Players::EachPlayer,
        &sequence(&[DRAW_IF_IT_IS, destroy(target())]),
    ));
    const TOKEN_AFTER: &[Ability] = &spell(&sequence(&[
        destroy(target()),
        if_then(Condition::Token(target()), &draw(you(), 1)),
    ]));
    // The new object the move made is asked where it is (CR 400.7j).
    const THOSE_ASKED_AFTER: &[Ability] = &spell(&sequence(&[
        destroy(target()),
        if_then(Condition::Is(those(), Filter::Any), &draw(you(), 1)),
    ]));
    const KEPT_OF_A_TARGET: &[Ability] = &spell(&sequence(&[
        destroy(target()),
        lose_life(its_controller(), 1),
        lose_life(controller_of(those()), 1),
        Effect::GainLife {
            player: you(),
            amount: Amount::Power(target()),
        },
    ]));
    const SOURCE_CONTROLLER_AFTER: &[Ability] = &spell(&sequence(&[
        sacrifice(this()),
        gain_life(controller_of(this()), 1),
    ]));
    const SOURCE_POWER_AFTER: &[Ability] = &spell(&sequence(&[
        exile(this()),
        Effect::GainLife {
            player: you(),
            amount: Amount::Power(this()),
        },
    ]));
    // An Aura that has left enchants nothing.
    const ENCHANTED_AFTER: &[Ability] = &spell(&sequence(&[
        sacrifice(this()),
        gain_life(controller_of(Objects::AttachedTo), 1),
    ]));
    assert_eq!(checked(ASKED_BEFORE), Ok(()));
    assert_eq!(checked(THOSE_ASKED_AFTER), Ok(()));
    assert_eq!(checked(KEPT_OF_A_TARGET), Ok(()));
    for refused in [
        ASKED_AFTER,
        ASKED_AFTER_A_BRANCH,
        ASKED_BY_EACH,
        TOKEN_AFTER,
        SOURCE_CONTROLLER_AFTER,
        SOURCE_POWER_AFTER,
        ENCHANTED_AFTER,
    ] {
        assert_eq!(checked(refused), Err(Malformed::LastKnown));
    }
}

/// In a card's `static` this panic is the build failure.
#[test]
#[should_panic(
    expected = "`ManaGain::Choice` and `ManaGain::Product` let the activator choose the kind"
)]
fn a_card_is_checked_as_it_is_built() {
    const RITUAL: &[Ability] =
        &[Ability::spell().effect(&add_mana(you(), ManaSet::one(ManaColor::Black)))];
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(RITUAL)));
    let _ = crate::card("Test Ritual", std::slice::from_ref(face));
}

#[test]
fn dungeon_rooms_refuse_instructions_that_need_a_source() {
    use crate::effect::build::{
        exile_linked, exile_until_this_leaves, flip_coin, put_onto_battlefield,
    };
    use crate::{Attacking, PutOnto, Room, Types};

    const ROOM: Trigger = Trigger::room(&Room::new("Chamber", &[]));
    // Putting a card onto the battlefield without attacking or linking needs no source,
    // as Throne of the Dead Three does.
    static PLAIN_PUT: Effect = put_onto_battlefield(&PutOnto {
        objects: target(),
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    });
    static DAMAGE: Effect = deal_damage_to(Players::EachOpponent, 2);
    static NESTED_DAMAGE: Effect = sequence(&[if_then(Condition::TurnOf(Players::You), &DAMAGE)]);
    static COIN: Effect = flip_coin(you());
    static LINKED_EXILE: Effect = exile_linked(target());
    static UNTIL_LEAVES: Effect = exile_until_this_leaves(target());
    static MUTATE: Effect = Effect::Mutate(target());
    static PUT_ATTACKING: Effect = put_onto_battlefield(&PutOnto {
        objects: target(),
        under: None,
        tapped: true,
        linked: false,
        attacking: Some(Attacking::WhatCostAttacked),
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    });
    static PUT_LINKED: Effect = put_onto_battlefield(&PutOnto {
        objects: target(),
        under: None,
        tapped: false,
        linked: true,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    });

    let room_checked = |effect: &'static Effect| {
        let abilities: &'static [Ability] = Box::leak(Box::new([Ability::room(&ROOM)
            .target(&A_CREATURE)
            .effect(effect)]));
        let face: &'static Face = Box::leak(Box::new(Face {
            types: Types::DUNGEON,
            abilities,
            has_mana_cost: true,
            ..Face::EMPTY
        }));
        CardDef {
            name: "Test Dungeon",
            shape: Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check()
    };

    assert_eq!(room_checked(&PLAIN_PUT), Ok(()));
    for refused in [
        &DAMAGE,
        &NESTED_DAMAGE,
        &COIN,
        &LINKED_EXILE,
        &UNTIL_LEAVES,
        &MUTATE,
        &PUT_ATTACKING,
        &PUT_LINKED,
    ] {
        assert_eq!(room_checked(refused), Err(Malformed::NeedsSource));
    }
}

#[test]
fn emblems_and_designations_refuse_instructions_that_need_a_source() {
    use crate::effect::build::lose_life;
    use crate::{PlayerDesignation, Types};

    static DAMAGE: Effect = deal_damage_to(Players::EachOpponent, 2);
    // An emblem is the source of damage its ability deals, and of nothing a permanent must do.
    static OK_EMBLEM: CardDef = CardDef {
        name: "Test Emblem",
        shape: Shape::Single,
        faces: &[Face {
            abilities: &[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .effect(&lose_life(Players::EachOpponent, 1)),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&DAMAGE),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    },
                    condition: None,
                    modifications: &[Modification::grant(0)],
                }),
            ],
            grants: &[Ability::triggered(&Trigger::ENTERS).effect(&DAMAGE)],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static GET_OK_EMBLEM: Effect = get_emblem(you(), &OK_EMBLEM);
    const MAKES_OK_EMBLEM: &[Ability] = &[Ability::spell().effect(&GET_OK_EMBLEM)];
    static BAD_EMBLEM: CardDef = CardDef {
        name: "Bad Emblem",
        shape: Shape::Single,
        faces: &[Face {
            abilities: &[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .effect(&Effect::MarkAbilityUsed),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static GET_BAD_EMBLEM: Effect = get_emblem(you(), &BAD_EMBLEM);
    const MAKES_BAD_EMBLEM: &[Ability] = &[Ability::spell().effect(&GET_BAD_EMBLEM)];
    // A designation's own ability also has no source.
    static BAD_DESIGNATION: CardDef = CardDef {
        name: "Bad Designation",
        shape: Shape::Designation(PlayerDesignation::Monarch),
        faces: &[Face {
            abilities: &[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&DAMAGE),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    assert_eq!(checked(MAKES_OK_EMBLEM), Ok(()));
    assert_eq!(checked(MAKES_BAD_EMBLEM), Err(Malformed::NeedsSource));
    assert_eq!(BAD_DESIGNATION.check(), Err(Malformed::NeedsSource));
}

mod ante;
mod attacked_by_name;
mod bending;
mod cast_memory;
mod colored_reduction;
mod compared_attackers;
mod counters;
mod craft;
mod cycled;
mod damaged_by_carried;
mod damaged_by_host;
mod damaged_by_target;
mod damaged_players;
mod departed;
mod dice;
mod dig;
mod distinct;
mod disturb;
mod durations;
mod enchanted_by_another;
mod entrants;
mod equip;
mod filter_players;
mod flanking;
mod flash_target;
mod kept_amounts;
mod layer_players;
mod may_pay;
mod mill;
mod one_at_a_time;
mod players_who;
mod recover;
mod ring;
mod sacrificed;
mod taps;
mod target_and_creatures;
mod target_controllers;
mod target_words;
mod that_many;
mod this_ability;
mod those;
mod unevaluated_amounts;
mod votes;
mod ward;

/// "Except by one or more creatures" and "by more than no creatures" say nothing a blocker
/// count reads: "can't be blocked" is `Governed::BeBlocked`.
#[test]
fn a_blocker_count_that_says_nothing_is_refused() {
    use crate::continuous::BlockedBy;
    use crate::phrases::blocked_by;
    static ONE_OR_MORE: RuleChange = blocked_by(Objects::This, BlockedBy::AtLeast(1));
    static NO_MORE_THAN_NONE: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(0));
    static TWO_OR_MORE: RuleChange = blocked_by(Objects::This, BlockedBy::AtLeast(2));
    let checked_rule =
        |rule: &'static RuleChange| checked(Box::leak(Box::new([Ability::rule_change(rule)])));
    assert_eq!(checked_rule(&ONE_OR_MORE), Err(Malformed::BlockedBy));
    assert_eq!(checked_rule(&NO_MORE_THAN_NONE), Err(Malformed::BlockedBy));
    assert_eq!(checked_rule(&TWO_OR_MORE), Ok(()));
}

/// "You may choose not to untap" is said only of the permanent itself.
#[test]
fn a_choice_not_to_untap_is_of_the_permanent_itself() {
    use crate::phrases::MAY_STAY_TAPPED;
    static OF_ARTIFACTS: RuleChange = RuleChange {
        what: Governed::UntapInUntapStep(Objects::All {
            zone: crate::ids::Zone::Battlefield,
            filter: Filter::Types(Types::ARTIFACT),
        }),
        ..MAY_STAY_TAPPED
    };
    static MAY_BLOCK: RuleChange = RuleChange {
        what: Governed::Block(Objects::This),
        ..MAY_STAY_TAPPED
    };
    let checked_rule =
        |rule: &'static RuleChange| checked(Box::leak(Box::new([Ability::rule_change(rule)])));
    assert_eq!(checked_rule(&MAY_STAY_TAPPED), Ok(()));
    assert_eq!(checked_rule(&OF_ARTIFACTS), Err(Malformed::Rules));
    assert_eq!(checked_rule(&MAY_BLOCK), Err(Malformed::Rules));
}

/// A second result asked after the first's instruction would read what that instruction did.
#[test]
fn a_flip_asked_about_after_another_instruction_is_refused() {
    use crate::effect::build::{
        flip_coin, if_else, if_you_lose_the_flip, if_you_win_the_flip, reflexive,
    };
    const WON: Effect = if_then(if_you_win_the_flip(), &draw(you(), 1));
    const LOST: Effect = if_then(if_you_lose_the_flip(), &draw(you(), 2));
    const BOTH_ARMS: &[Ability] = &[Ability::spell().effect(&sequence(&[
        flip_coin(you()),
        if_else(if_you_win_the_flip(), &draw(you(), 1), &draw(you(), 2)),
    ]))];
    const TWO_SENTENCES: &[Ability] =
        &[Ability::spell().effect(&sequence(&[flip_coin(you()), WON, LOST]))];
    const AFTER_A_DRAW: &[Ability] =
        &[Ability::spell().effect(&sequence(&[flip_coin(you()), draw(you(), 1), LOST]))];
    // A reflexive ability does nothing itself, so the flip is still there for the second.
    const TWO_REFLEXIVE: &[Ability] = &[
        Ability::spell().effect(&sequence(&[
            flip_coin(you()),
            reflexive(if_you_win_the_flip(), 1),
            reflexive(if_you_lose_the_flip(), 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
    ];
    assert_eq!(checked(BOTH_ARMS), Ok(()));
    assert_eq!(checked(TWO_SENTENCES), Err(Malformed::StaleFlip));
    assert_eq!(checked(AFTER_A_DRAW), Err(Malformed::StaleFlip));
    assert_eq!(checked(TWO_REFLEXIVE), Ok(()));
}
