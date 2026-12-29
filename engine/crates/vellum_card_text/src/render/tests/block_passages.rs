//! Passages whose words come from several instructions or abilities taken together.

use crate::prelude::*;
use crate::render::tests::one_face;
use crate::render::{render, render_ability};
use vellum_card::{DividedTotal, SpecIx};

/// Two abilities that differ only in the zone they work in are printed as one.
#[test]
fn an_ability_of_the_battlefield_and_the_graveyard_is_one_sentence() {
    static ANGEL: CardDef = one_face(
        "Firemane Angel",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .only_if(&Condition::OnBattlefield(this()))
                .effect(&may(you(), &gain_life(you(), 1))),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .in_graveyard()
                .only_if(&exists(&this_card_in_graveyard()))
                .effect(&may(you(), &gain_life(you(), 1)))
                .in_paragraph_before(),
        ])],
    );
    assert_eq!(
        render(&ANGEL),
        "At the beginning of your upkeep, if this card is in your graveyard or on the \
         battlefield, you may gain 1 life."
    );
}

/// The cards not paid for are gone by the last sentence, so it calls what is left the rest.
#[test]
fn a_payment_for_each_looked_at_card_leaves_the_rest() {
    static SPELL: Ability = Ability::spell().effect(&sequence(&[
        look_at(you(), top_of_library(&Players::You, 5)),
        for_each_object(
            Objects::LookedAt,
            &unless(
                &put_into_graveyard(Objects::Each),
                you(),
                Cost::part(&CostPart::Life(2)),
            ),
        ),
        return_to_hand(Objects::LookedAt),
    ]));
    assert_eq!(
        render_ability(&SPELL),
        "Look at the top five cards of your library. For each card, put that card into your \
         graveyard unless you pay 2 life. Then put the rest into your hand."
    );
}

/// A cost change to everyone's abilities names its exception after the cost.
#[test]
fn a_cost_change_to_all_activated_abilities_excepts_mana_abilities() {
    static FIELD: Ability = Ability::rule_change(&RuleChange::ability_costs(
        Players::EachPlayer,
        AbilityCost {
            sources: AbilitySources::Any,
            mana_abilities: false,
            less: 0,
            min_mana: 0,
            more: 2,
            only: CostedAbilities::Any,
            targeting: None,
        },
    ));
    assert_eq!(
        render_ability(&FIELD),
        "Activated abilities cost {2} more to activate unless they're mana abilities."
    );
}

/// With no source to name, the replaced event is the damage, and the permanent is "it".
#[test]
fn damage_from_anywhere_becomes_counters_on_it() {
    static HYDRA: Ability = Ability::replacing(&Replacement::damage_as_counters(
        &DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(this())),
            combat: None,
        },
        CounterKind::PlusOne,
    ));
    assert_eq!(
        render_ability(&HYDRA),
        "If damage would be dealt to this permanent, put that many +1/+1 counters on it instead."
    );
}

/// One coin counted by its face has an instruction for each side and no winner.
#[test]
fn one_coin_says_what_each_face_does() {
    static FLIP: CoinFlips = CoinFlips {
        per_lose: &copy_spell(target()),
        ..CoinFlips::count_heads(1, &counter(target()))
    };
    static ODDS: Ability = Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&Effect::flip_coins(&FLIP));
    assert_eq!(
        render_ability(&ODDS),
        "Flip a coin. If it comes up heads, counter target instant or sorcery spell. If it \
         comes up tails, copy that spell and you may choose new targets for the copy."
    );
}

/// Skipping a turn for each heads is said as skipping that many turns.
#[test]
fn turns_skipped_for_heads_are_counted_once() {
    static SKIP: Effect = Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipTurn(
        Players::Target(SpecIx::new(0)),
    )));
    static FLIP: CoinFlips = CoinFlips::count_heads(5, &do_times(&Amount::ThatMany, &SKIP));
    static SKIPS: Ability = Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::flip_coins(&FLIP));
    assert_eq!(
        render_ability(&SKIPS),
        "Flip five coins. Target opponent skips their next X turns, where X is the number of \
         coins that came up heads."
    );
}

/// Damage divided by the source's own power says so, and each creature hit answers.
#[test]
fn damage_divided_by_power_is_answered_by_each_target() {
    static TAP: Ability = Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&Amount::Power(this())),
                },
            },
            Effect::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(this()),
                amount: Amount::Power(target()),
            },
        ]));
    assert_eq!(
        render_ability(&TAP),
        "{T}: This permanent deals damage equal to its power divided as you choose among any \
         number of target creatures. Each of those creatures deals damage equal to its power to \
         this permanent."
    );
}

/// A bonus of twice the number of colors is two for each color.
#[test]
fn a_doubled_color_count_is_said_for_each_color() {
    const TWICE: Amount = Amount::Times(2, &Amount::ColorsOf(target()));
    static MIGHT: Ability = Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&TWICE, &TWICE)],
            Duration::EndOfTurn,
        ));
    assert_eq!(
        render_ability(&MIGHT),
        "Target creature gets +2/+2 until end of turn for each of its colors."
    );
}

/// Several cards put on top of a library go there in any order.
#[test]
fn several_searched_cards_go_on_top_in_any_order() {
    static SEARCH: Ability = Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Types(Types::CREATURE),
        count: Amount::Fixed(3),
        found: Found::RevealOnTopAfterShuffle,
    });
    assert_eq!(
        render_ability(&SEARCH),
        "Search your library for up to three creature cards, reveal them, then shuffle and put \
         those cards on top in any order."
    );
}

/// The card put onto the battlefield gains its ability before the others go to the bottom.
#[test]
fn a_dug_card_gains_its_ability_before_the_rest_are_moved() {
    static TOUCH: CardDef = one_face(
        "Aethermage's Touch",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&[Ability::spell().effect(&sequence(&[
                Effect::Dig {
                    player: you(),
                    library: None,
                    look: Amount::Fixed(4),
                    take: Taken::ChooseRevealed(&Choose {
                        count: 1,
                        up_to: true,
                        filter: Filter::Types(Types::CREATURE),
                        to: PutTo::Battlefield { tapped: false },
                        different: None,
                    }),
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Bottom(LibraryOrder::Any),
                },
                modify(those(), &[Modification::grant(0)], Duration::Indefinite),
            ]))])
            .grants(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .effect(&return_to_hand(this())),
            ])],
    );
    assert_eq!(
        render(&TOUCH),
        "Reveal the top four cards of your library. You may put a creature card from among them \
         onto the battlefield. It gains \"At the beginning of your end step, return \
         Aethermage's Touch to its owner's hand.\" Then put the rest of the cards revealed this way on \
         the bottom of your library in any order."
    );
}
