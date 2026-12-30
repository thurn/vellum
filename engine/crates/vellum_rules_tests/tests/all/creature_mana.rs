//! Mana counted by the card type of what made it (`PaidAmount::ManaSpentFromType`), as "Whenever you cast
//! a creature spell, if three or more mana from creatures was spent to cast it, draw a card."
//! ([CR 106.3]): "the source of that mana is the source of that ability".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063

use vellum_card::effect::build::{counter, gain_life, target, you};
use vellum_card::{
    Ability, AlsoPays, Amount, CardDef, Comparison, Condition, Cost, CostPart, Face, Filter,
    ManaColor, ManaRestriction, ManaSet, Objects, PaidAmount, Players, TargetSpec, Trigger, Types,
    ZoneSet, card, mana,
};

use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, Profile};

const THREE: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpentFromType {
        objects: Objects::TriggeredOn,
        from: Types::CREATURE,
    }),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

/// "Whenever you cast a creature spell, if three or more mana from creatures was spent to cast it,
/// you gain 1 life."
static KEEPER: CardDef = card(
    "Test Keeper",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .only_if(&THREE)
        .effect(&gain_life(you(), 1))])],
);

const WHITE: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::White));

static FOR_CREATURES: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::CREATURE),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

const BODY: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1);

static ELF: CardDef = card("Test Elf", &[BODY.abilities(&[WHITE])]);

/// Its mana may be spent only to cast a creature spell.
static SHEPHERD: CardDef = card(
    "Test Shepherd",
    &[BODY.abilities(&[WHITE.spent_only(&FOR_CREATURES)])],
);

/// "Sacrifice this creature: Add {W}."
static OFFERING: CardDef = card(
    "Test Offering",
    &[BODY.abilities(&[Ability::mana(
        Cost::of(mana("{0}"), &[CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::White),
    )])],
);

static FIELD: CardDef = card(
    "Test Field",
    &[Face::EMPTY.types(Types::LAND).abilities(&[WHITE])],
);

static GIANT: CardDef = card("Test Giant", &[BODY.cost(mana("{2}{W}"))]);

/// A {2}{W} sorcery that does nothing.
static RITE: CardDef = card(
    "Test Rite",
    &[Face::EMPTY
        .cost(mana("{2}{W}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

/// {0}: "Counter target spell."
static DENIAL: CardDef = card(
    "Test Denial",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &KEEPER, &ELF, &SHEPHERD, &OFFERING, &FIELD, &GIANT, &RITE, &DENIAL,
]);

const DECK: &Decklist = &[
    (4, KEEPER.name),
    (8, ELF.name),
    (8, SHEPHERD.name),
    (8, OFFERING.name),
    (8, FIELD.name),
    (8, GIANT.name),
    (4, RITE.name),
    (4, DENIAL.name),
];

const GREEDY: Profile = Profile {
    payment: Payment::Greedy,
    ..Profile::EXACT
};

/// A game in which the starting player controls the enchantment and `sources`.
fn with(profile: Profile, sources: &[&str]) -> Game {
    let mut g = Game::with(&CARDS, DECK, profile);
    g.give(g.me, KEEPER.name, Zone::Battlefield);
    for source in sources {
        g.give(g.me, source, Zone::Battlefield);
    }
    g
}

/// Casts the card named `name` with the first payment offered.
fn casts(g: &mut Game, name: &str) -> Slot {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    spell
}

/// How much life its controller gains from casting the card named `name`.
fn gained(g: &mut Game, name: &str) -> i64 {
    let before = g.s.player(g.me).life();
    casts(g, name);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    i64::from(g.s.player(g.me).life() - before)
}

/// The payment takes the creatures' mana before the lands', and three of it is enough.
#[test]
fn a_creature_spell_paid_for_by_three_creatures_counts() {
    for profile in [Profile::EXACT, GREEDY] {
        let mut g = with(
            profile,
            &[
                FIELD.name, FIELD.name, FIELD.name, ELF.name, ELF.name, ELF.name,
            ],
        );
        assert_eq!(gained(&mut g, GIANT.name), 1, "{profile:?}");
    }
}

/// Two mana from creatures and one from a land is not enough.
#[test]
fn two_mana_from_creatures_is_too_little() {
    let mut g = with(Profile::EXACT, &[FIELD.name, ELF.name, ELF.name]);
    assert_eq!(gained(&mut g, GIANT.name), 0);
}

/// A spell the ability is not about reads nothing, and pays with whatever it did before.
#[test]
fn a_noncreature_spell_does_not_count() {
    let mut g = with(Profile::EXACT, &[ELF.name, ELF.name, ELF.name]);
    assert_eq!(gained(&mut g, RITE.name), 0);
}

/// Another player's creature spell is none of "you cast".
#[test]
fn an_opponents_spell_does_not_count() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, KEEPER.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(g.me, ELF.name, Zone::Battlefield);
    }
    let before = g.s.player(g.them).life();
    casts(&mut g, GIANT.name);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.them).life(), before);
}

/// Mana whose spending is restricted, and mana from a creature sacrificed for it, are from
/// creatures too.
#[test]
fn restricted_mana_and_a_sacrificed_creature_count() {
    let mut g = with(
        Profile::EXACT,
        &[SHEPHERD.name, SHEPHERD.name, OFFERING.name],
    );
    assert_eq!(gained(&mut g, GIANT.name), 1);
}

/// Two of the enchantment each see the same mana.
#[test]
fn two_abilities_each_count() {
    let mut g = with(Profile::EXACT, &[KEEPER.name, ELF.name, ELF.name, ELF.name]);
    assert_eq!(gained(&mut g, GIANT.name), 2);
}

/// The ability checks its condition again as it resolves ([CR 603.4]): "it checks the stated
/// condition again as it resolves". A spell countered in response was still cast with that mana
/// (see CR 608.2h).
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
#[test]
fn the_number_outlives_a_countered_spell() {
    let mut g = with(Profile::EXACT, &[ELF.name; 3]);
    let before = g.s.player(g.me).life();
    let denial = g.give(g.me, DENIAL.name, Zone::Hand);
    let giant = casts(&mut g, GIANT.name);
    g.pick(cast(denial));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(giant);
    }
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(giant).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).life(), before + 1);
}

#[cfg(test)]
mod greatest_power_evaluation {
    use crate::facade::card::ObjectAbility;
    use vellum_card::prelude::{
        Ability, Amount, CardDef, Comparison, Condition, Cost, CostPart, Face, Filter, Objects,
        Players, Stat, StatValue, Term, Trigger, TriggerEvent, Types, Zone as CardZone, card,
        cards_in, creature, creature_you_control, draw, exile, if_then, mana, may,
        may_choose_hidden, onto_battlefield, permanents, put_onto_battlefield, sequence, target,
        those, you,
    };
    use vellum_card::{Prompt, Purpose, Subject, TargetSpec};

    use crate::facade::state::Zone;
    use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

    use super::super::cast::{Game, cast};
    use super::super::events::resolve_all;

    const THEIR_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

    static WATCHER: CardDef = card(
        "Test Power Watcher",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(
                &const { Trigger::of(TriggerEvent::Enters, Subject::Another(creature())) },
            )
            .effect(&if_then(
                Condition::StrictlyGreatestPower(Objects::TriggeredOn),
                &may(THEIR_CONTROLLER, &draw(THEIR_CONTROLLER, 1)),
            ))])],
    );

    static MANA_SOURCE: CardDef = card(
        "Test Greatest Mana",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::mana_of(
                Cost::of(mana("{0}"), &[CostPart::TAP]),
                &[Term::any_combination(Amount::Greatest(
                    Stat::Power,
                    &permanents(creature_you_control()),
                ))],
            )])],
    );

    static MEEK_PUT: CardDef = card(
        "Test Meek Put",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[
                Ability::activated(Cost::mana(mana("{0}"))).effect(&sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(
                            CardZone::Hand,
                            &you(),
                            Filter::All(&[
                                creature(),
                                Filter::stat(
                                    Stat::PowerPlusToughness,
                                    Comparison::AtMost,
                                    StatValue::Number(5),
                                ),
                            ]),
                        ),
                        Prompt::new(Purpose::Look).most(1),
                    ),
                    put_onto_battlefield(&onto_battlefield(those())),
                ])),
            ])],
    );

    static NEG_TWO: CardDef = card(
        "Test Neg Two",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::CREATURE)
            .power_toughness(-2, 4)],
    );
    static NEG_ONE: CardDef = card(
        "Test Neg One",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::CREATURE)
            .power_toughness(-1, 6)],
    );
    static THREE_THREE: CardDef = card(
        "Test Three Three",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::CREATURE)
            .power_toughness(3, 3)],
    );
    static BLINK: CardDef = card(
        "Test Blink",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]))])],
    );

    static CARDS: CardTable = CardTable::new(&[
        &WATCHER,
        &MANA_SOURCE,
        &MEEK_PUT,
        &NEG_TWO,
        &NEG_ONE,
        &THREE_THREE,
        &BLINK,
    ]);

    const DECK: &Decklist = &[
        (4, WATCHER.name),
        (4, MANA_SOURCE.name),
        (4, MEEK_PUT.name),
        (4, NEG_TWO.name),
        (4, NEG_ONE.name),
        (4, THREE_THREE.name),
        (4, BLINK.name),
    ];

    fn hand_count(g: &Game, seat: crate::facade::ids::Seat) -> usize {
        g.s.zone(crate::facade::state::ZoneKey::Of(seat, Zone::Hand))
            .count() as usize
    }

    #[test]
    fn strictly_greatest_power_alone_draws_and_tie_does_not() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.give(g.me, WATCHER.name, Zone::Battlefield);
        g.on_top(g.me, NEG_ONE.name);
        let first = g.give(g.me, THREE_THREE.name, Zone::Hand);
        g.pick(cast(first));
        g.pass_both(); // spell resolves, trigger fires
        g.pass_both(); // trigger resolves -> offers draw (no other creature)
        assert_eq!(g.current().kind, DecisionKind::YesNo);
        g.pick(Opt::Yes);
        assert_eq!(hand_count(&g, g.me), 1);

        // Tie: casting a second 3/3 does not offer a draw.
        let second = g.give(g.me, THREE_THREE.name, Zone::Hand);
        g.pick(cast(second));
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert_eq!(hand_count(&g, g.me), 1);
    }

    #[test]
    fn strictly_greatest_power_compares_negative_powers_signed() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.give(g.me, WATCHER.name, Zone::Battlefield);
        g.give(g.me, NEG_TWO.name, Zone::Battlefield);
        g.on_top(g.me, THREE_THREE.name);
        let entrant = g.give(g.me, NEG_ONE.name, Zone::Hand);
        g.pick(cast(entrant));
        g.pass_both();
        g.pass_both();
        assert_eq!(g.current().kind, DecisionKind::YesNo);
        g.pick(Opt::Yes);
        assert_eq!(hand_count(&g, g.me), 1);
    }

    #[test]
    fn strictly_greatest_power_uses_last_known_power_after_blink() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.give(g.me, WATCHER.name, Zone::Battlefield);
        g.give(g.me, NEG_TWO.name, Zone::Battlefield);
        g.on_top(g.me, NEG_TWO.name);
        let blink = g.give(g.me, BLINK.name, Zone::Hand);
        let entrant = g.give(g.me, THREE_THREE.name, Zone::Hand);
        g.pick(cast(entrant));
        g.pass_both(); // entrant enters, trigger queued
        g.pick(cast(blink));
        if g.current().kind == DecisionKind::Target {
            g.pick_object(entrant);
        }
        g.pass_both(); // blink resolves, new 3/3 enters and queues second trigger
        // Resolve second trigger (new 3/3 IS strictly greatest vs -2) -> accept draw
        g.pass_both();
        assert_eq!(g.current().kind, DecisionKind::YesNo);
        g.pick(Opt::Yes);
        assert_eq!(hand_count(&g, g.me), 1);
        // Resolve first trigger (old 3/3 LKI power 3 ties new 3/3 power 3) -> no draw
        g.pass_both();
        assert_eq!(hand_count(&g, g.me), 1);
    }

    #[test]
    fn power_plus_toughness_in_hand_counts_negative_stats() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let meek = g.give(g.me, MEEK_PUT.name, Zone::Battlefield);
        let neg_one = g.give(g.me, NEG_ONE.name, Zone::Hand); // -1 + 6 = 5 (eligible)
        let three_three = g.give(g.me, THREE_THREE.name, Zone::Hand); // 3 + 3 = 6 (ineligible)
        g.pick(Opt::Activate {
            slot: meek,
            ability: ObjectAbility::own(0),
        });
        g.pass_both();
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        assert!(d.candidates.option(Choice(0)).is_some());
        g.pick(Opt::Object(neg_one));
        assert_eq!(g.s.object(neg_one).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(three_three).zone(), Zone::Hand);
    }
}
