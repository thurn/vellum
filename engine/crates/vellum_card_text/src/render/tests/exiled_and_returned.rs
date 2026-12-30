//! Permanents that return as something else, cards exiled with a permanent, and damage prevented
//! for cards milled or drawn, against Enduring Courage, Ghost Vacuum, The Mindskinner, Sokrates,
//! Athenian Teacher and Valgavoth, Terror Eater.

use super::{one_face, render};
use crate::effect::Recipients;
use crate::prelude::*;

#[test]
fn a_creature_returns_as_an_enchantment() {
    static COURAGE: CardDef = one_face(
        "Test Courage",
        &[Face::EMPTY
            .types(Types::CREATURE.union(Types::ENCHANTMENT))
            .power_toughness(3, 3)
            .abilities(&[returns_as_an_enchantment()])],
    );
    assert_eq!(
        render(&COURAGE),
        "When this permanent dies, if it was a creature, return it to the battlefield under its \
         owner's control. It's an enchantment."
    );
}

#[test]
fn a_nonland_creature_returns_as_a_land_with_a_name() {
    static MOON: PutOnto = PutOnto {
        tapped: true,
        changed: &[
            Modification::SetTypes(Types::LAND),
            Modification::SetName("Moon"),
            Modification::grant(0),
        ],
        ..onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), Players::You)
    };
    static PRINCESS: CardDef = one_face(
        "Test Princess",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(3, 2)
            .abilities(&[Ability::triggered(&Trigger::DIES)
                .only_if(&Condition::Is(
                    Objects::TriggeredOn,
                    Filter::All(&[creature(), Filter::Not(&Filter::Types(Types::LAND))]),
                ))
                .effect(&put_onto_battlefield(&MOON))])
            .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 1))])],
    );
    assert_eq!(
        render(&PRINCESS),
        "When this creature dies, if it was a nonland creature, return it to the battlefield \
         tapped under your control. It's a land named Moon. It gains \"{T}: Add {C}.\""
    );
}

#[test]
fn cards_exiled_with_an_artifact_return_as_spirits() {
    static SPIRITS: PutOnto = PutOnto {
        objects: matching(&exiled_with_this(), creature()),
        under: Some(Players::You),
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[(CounterKind::Flying, Amount::Fixed(1))],
        changed: &[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::AddSubtype(Subtype::Spirit),
        ],
        attacking_if: None,
        counters_if: None,
    };
    static VACUUM: CardDef = one_face(
        "Test Vacuum",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::TAP).effect(&put_onto_battlefield(&SPIRITS))])],
    );
    assert_eq!(
        render(&VACUUM),
        "{T}: Put each creature card exiled with this artifact onto the battlefield under your \
         control with a flying counter on it. Each of them is a 1/1 Spirit in addition to its \
         other types."
    );
}

#[test]
fn damage_is_prevented_for_a_mill() {
    static MATCHING: DamageMatch = DamageMatch {
        source: yours(),
        to: Some(Recipients::Players(Players::EachOpponent)),
        combat: None,
    };
    static SKINNER: CardDef = one_face(
        "Test Skinner",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::replacing(&Replacement::prevents_damage_to_mill(
                &MATCHING,
                Players::EachOpponent,
            ))])],
    );
    assert_eq!(
        render(&SKINNER),
        "If a source you control would deal damage to an opponent, prevent that damage and each \
         opponent mills that many cards."
    );
}

#[test]
fn a_creature_gains_a_prevention_that_has_both_players_draw() {
    static MATCHING: DamageMatch = DamageMatch {
        source: Filter::OneOf(&Objects::This),
        to: Some(Recipients::Players(Players::EachPlayer)),
        combat: Some(true),
    };
    static TEACHER: CardDef = one_face(
        "Test Teacher",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(0, 4)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: Some(Condition::Not(&Condition::Is(
                        Objects::This,
                        Filter::Tapped,
                    ))),
                    modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
                }),
                Ability::activated(Cost::TAP)
                    .target(&TargetSpec::creature())
                    .effect(&modify(
                        target(),
                        &[Modification::grant(0)],
                        Duration::EndOfTurn,
                    )),
            ])
            .grants(&[Ability::replacing(
                &Replacement::prevents_damage_and_both_draw_half(&MATCHING),
            )])],
    );
    assert_eq!(
        render(&TEACHER),
        "As long as this creature is untapped, it has hexproof.\n{T}: Target creature gains \"If \
         this creature would deal combat damage to a player, prevent that damage. This \
         creature's controller and that player each draw half that many cards, rounded down.\" \
         until end of turn."
    );
}

#[test]
fn cards_exiled_with_a_creature_are_played_for_life() {
    static PLAY: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::CastExiledWithThis {
            flash: false,
            any_mana: false,
            lands: true,
            pay_life: true,
        },
        when: When::AsUsual,
    };
    static EATER: CardDef = one_face(
        "Test Eater",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::rule_change(&PLAY).only_if(&Condition::TurnOf(Players::You))])],
    );
    assert_eq!(
        render(&EATER),
        "During your turn, you may play cards exiled with this enchantment. If you cast a spell \
         this way, pay life equal to its mana value rather than pay its mana cost."
    );
}

#[test]
fn some_spells_among_the_cards_you_own_exiled_with_a_creature_are_cast() {
    static CAST: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::CastOwnedExiledWithThis {
            spells: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(crate::Subtype::Dinosaur),
            ]),
            enters_with: Some((crate::CounterKind::Finality, 1)),
        },
        when: When::AsUsual,
    };
    static KEEPER: CardDef = one_face(
        "Test Keeper",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::rule_change(&CAST)])],
    );
    assert_eq!(
        render(&KEEPER),
        "You may cast Dinosaur creature spells from among cards you own exiled with this \
         creature. If you cast a spell this way, that creature enters with a finality counter on \
         it."
    );
}

#[test]
fn lands_and_one_spell_each_turn_are_played_from_exile() {
    static PLAY: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::PlayLinkedOneSpellPerTurn,
        when: When::AsUsual,
    };
    static HOARD: CardDef = one_face(
        "Test Hoard",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::rule_change(&PLAY)])],
    );
    assert_eq!(
        render(&HOARD),
        "You may play lands from among cards exiled with this enchantment.\nYou may cast spells \
         from among cards exiled with this enchantment. You can't cast more than one spell this \
         way each turn."
    );
}

#[test]
fn the_one_card_a_creature_exiles_as_it_enters_is_the_exiled_card() {
    const VALUE: Amount = Amount::ManaValue(Objects::ExiledWithThis);
    static STORY: CardDef = one_face(
        "Test Story",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            Ability::replacing(&Replacement::exile_from_your_graveyard_as_enters(
                &Filter::Types(Types::SORCERY),
            )),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::DefinePt {
                    power: Some(&VALUE),
                    toughness: Some(&VALUE),
                }],
            }),
        ])],
    );
    assert_eq!(
        render(&STORY),
        "As this creature enters, exile a sorcery card from your graveyard.\nThis creature's \
         power and toughness are each equal to the exiled card's mana value."
    );
}

#[test]
fn a_dying_creature_is_exiled_instead_for_a_turn() {
    static DYING: Replacement = Replacement::put_into(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::InZone(crate::Zone::Battlefield),
        ]),
        crate::Zone::Graveyard,
        crate::Zone::Exile,
    );
    static ECLIPSE: CardDef = one_face(
        "Test Eclipse",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[
                Ability::spell().effect(&crate::effect::build::replace_until(
                    &DYING,
                    crate::Duration::EndOfTurn,
                )),
            ])],
    );
    assert_eq!(
        render(&ECLIPSE),
        "If a creature an opponent controls would die this turn, exile it instead."
    );
}

#[test]
fn a_creature_escapes_with_an_ability() {
    static ROBBER: CardDef = one_face(
        "Test Robber",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(3, 3)
            .abilities(&[
                Ability::escape(),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: Some(Condition::Paid(crate::CastingKind::Escape)),
                    modifications: &[Modification::grant(0)],
                }),
            ])
            .grants(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&draw(Players::You, 1)),
            ])
            .casting(&[CastingOption::Escape {
                cost: mana("{3}{U}"),
                parts: &[CostPart::exile_other(
                    5,
                    crate::Zone::Graveyard,
                    Filter::Any,
                )],
            }])],
    );
    assert_eq!(
        render(&ROBBER),
        "Escape—{3}{U}, Exile five other cards from your graveyard. (You may cast this card from \
         your graveyard for its escape cost.)\nThis creature escapes with \"Whenever this \
         creature deals combat damage to a player, draw a card.\""
    );
}

#[test]
fn spells_among_one_card_of_each_opponent_cost_life() {
    static PACT: CardDef = one_face(
        "Test Pact",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                exile(top_of_library(&Players::EachOpponent, 1)),
                permit_cast(
                    Players::You,
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.pay_life_mana_value().worded_this_turn(),
                ),
            ]))])],
    );
    assert_eq!(
        render(&PACT),
        "Each opponent exiles the top card of their library. You may cast spells from among those \
         cards this turn. If you cast a spell this way, pay life equal to that spell's mana value \
         rather than pay its mana cost."
    );
}

#[test]
fn copies_of_each_exiled_card_with_a_counter() {
    static KICKS: CardDef = one_face(
        "Test Kicks",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(3, 3)
            .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(
                &may_cast_any_number_of_copies(
                    Players::You,
                    Objects::All {
                        zone: crate::Zone::Exile,
                        filter: Filter::All(&[
                            Filter::Owned(&Players::You),
                            with_counter(CounterKind::Kick),
                        ]),
                    },
                    &CastTerms::PLAIN,
                ),
            )])],
    );
    assert_eq!(
        render(&KICKS),
        "Whenever this creature attacks, copy each exiled card you own with a kick counter on it. \
         You may cast the copies."
    );
}
