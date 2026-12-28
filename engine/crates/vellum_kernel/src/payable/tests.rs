use vellum_card::{
    Amount, CastingOption, Condition, Cost, CounterKind, Effect, Face, Filter, ManaColor, ManaCost,
    ManaSet, Objects, Players, Types,
};

use super::*;
use crate::format::Format;
use crate::table::{CardTable, GameTable, TableError};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

const fn activated(cost: Cost) -> Ability {
    Ability::activated(cost)
}

static FILLER: CardDef = CardDef {
    name: "Filler",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// Every part of an activation cost the engine pays, and each cost a spell is cast with.
static PAID: CardDef = CardDef {
    name: "Paid",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[
            activated(Cost::of(
                ManaCost::generic(2),
                &[
                    CostPart::TAP,
                    CostPart::SACRIFICE,
                    CostPart::remove(CounterKind::Story),
                    CostPart::waterbend(2),
                ],
            )),
            activated(Cost::loyalty(-2)),
            Ability::cycling(ManaCost::generic(1)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ],
        grants: &[Ability::crew(3)],
        additional_cost: &[CostPart::exile(2, Zone::Graveyard, Filter::Any)],
        casting: &[vellum_card::CastingOption::Evoke {
            cost: ManaCost::NONE,
            parts: &[CostPart::exile(1, Zone::Hand, CREATURE)],
        }],
        ..Face::EMPTY
    }],
    tokens: &[],
};
const SACRIFICE_A_CREATURE: CostPart = CostPart::sacrifice(CREATURE);
static ALTAR: CardDef = CardDef {
    name: "Altar",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(Cost::of_parts(&[SACRIFICE_A_CREATURE]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};
static MAKER: CardDef = CardDef {
    name: "Maker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[],
    tokens: &[&ALTAR],
};
static RITE: CardDef = CardDef {
    name: "Rite",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        additional_cost: &[SACRIFICE_A_CREATURE],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "{T}, Exert this artifact: Add {U}{U}."
static EXERT_MANA: CardDef = vellum_card::definition::card(
    "Exert Mana",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::EXERT]),
            ManaSet::of(ManaColor::Blue, 2),
        )],
        ..Face::EMPTY
    }],
);
/// "Exert this artifact: Add {U}.", which could be paid forever (see CR 701.43b).
static EXERT_ALONE: CardDef = vellum_card::definition::card(
    "Exert Alone",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::EXERT]),
            ManaSet::one(ManaColor::Blue),
        )],
        ..Face::EMPTY
    }],
);
/// "Exile this artifact: ...", which the casting steps pay once the mana is.
static BLOODLETTER: CardDef = CardDef {
    name: "Bloodletter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(Cost::of_parts(&[CostPart::This(
            CostAction::Exile,
        )]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Exile this card from your hand: ..." of an ability that is no mana ability, which no code
/// pays.
static HAND_EXILER: CardDef = CardDef {
    name: "Hand Exiler",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(EXILE_THIS).in_hand()],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Return this card to its owner's hand: ...", of a card in that hand.
static HAND_BOUNCER: CardDef = CardDef {
    name: "Hand Bouncer",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(Cost::of_parts(&[CostPart::RETURN_THIS])).in_hand()],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Discard a card, Sacrifice a creature: ..."
static DISCARDING_ALTAR: CardDef = CardDef {
    name: "Discarding Altar",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(Cost::of_parts(&[
            CostPart::discard(Filter::Any),
            SACRIFICE_A_CREATURE,
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "{T}, Pay 1 life: Add one mana of any color.", "{1}: Add one mana of any color." and "Pay 3
/// life: Add {R}."
static LIFE_MANA: CardDef = CardDef {
    name: "Life Mana",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[
            Ability::mana(
                Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
                ManaSet::any_color(1),
            ),
            Ability::mana(Cost::mana(ManaCost::generic(1)), ManaSet::any_color(1)),
            Ability::mana(
                Cost::of_parts(&[CostPart::Life(3)]),
                ManaSet::one(ManaColor::Red),
            ),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Pay 1 life, Sacrifice this artifact: Add {R}.", which no payment pays yet.
static LIFE_PETAL: CardDef = CardDef {
    name: "Life Petal",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::Life(1), CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Red),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
static FORAGER: CardDef = CardDef {
    name: "Forager",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(Cost::of_parts(&[CostPart::OneOf(&[
            Cost::TAP,
            Cost::mana(ManaCost::generic(3)),
        ])]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};
static TWICE_BENT: CardDef = CardDef {
    name: "Twice Bent",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(Cost::of(
            ManaCost::generic(2),
            &[CostPart::waterbend(1), CostPart::waterbend(1)],
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};
static FILTER_LAND: CardDef = CardDef {
    name: "Filter Land",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of(ManaCost::generic(1), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Blue),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "{T}: Add {W}{U}.": two terms, which no payment adds yet.
static KAROO: CardDef = CardDef {
    name: "Karoo",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana_of(
            Cost::TAP,
            &[
                vellum_card::Term::one(ManaColor::White),
                vellum_card::Term::one(ManaColor::Blue),
            ],
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// Its effect reads the creature its crew cost tapped, which the engine does not keep.
static REMEMBERER: CardDef = CardDef {
    name: "Rememberer",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::crew(1).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Power(Objects::Paid(CostAction::Tap)),
        })],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Discard a creature card: You gain life equal to the discarded card's power.": of a discarded
/// card an activated ability may ask only what kind of card it was and its mana value.
static DISCARDER: CardDef = CardDef {
    name: "Discarder",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: CREATURE,
                measure: Measure::Count(1),
                other: false,
            },
        )]))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Power(Objects::Paid(CostAction::Discard)),
        })],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Sacrifice a creature: Add {C}.": an outlet mana ability.
static OUTLET: CardDef = CardDef {
    name: "Outlet",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of(ManaCost::NONE, &[SACRIFICE_A_CREATURE]),
            ManaSet::one(ManaColor::Colorless),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "[Action] two creatures you control: Add {C}."
const fn two_creatures(action: CostAction) -> CostPart {
    CostPart::Chosen(
        action,
        Chosen {
            zone: Zone::Battlefield,
            filter: CREATURE,
            measure: Measure::Count(2),
            other: false,
        },
    )
}
static PAIR_TAPPER: CardDef = CardDef {
    name: "Pair Tapper",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of(ManaCost::NONE, &[two_creatures(CostAction::Tap)]),
            ManaSet::one(ManaColor::Colorless),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
static PAIR_SACRIFICER: CardDef = CardDef {
    name: "Pair Sacrificer",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of(ManaCost::NONE, &[two_creatures(CostAction::Sacrifice)]),
            ManaSet::one(ManaColor::Colorless),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "{T}, Tap an untapped creature you control: Add one mana of any color."
static TAP_OUTLET: CardDef = CardDef {
    name: "Tap Outlet",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of(
                ManaCost::NONE,
                &[
                    CostPart::TAP,
                    CostPart::Chosen(
                        CostAction::Tap,
                        Chosen {
                            zone: Zone::Battlefield,
                            filter: CREATURE,
                            measure: Measure::Count(1),
                            other: false,
                        },
                    ),
                ],
            ),
            ManaSet::any_color(1),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "{T}, Exile [n] cards from your graveyard: Add one mana of any color.", or without {T}.
const fn exiles_for_mana(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}
static GRAVEYARD_OUTLET: CardDef = exiles_for_mana(
    "Graveyard Outlet",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of(
                ManaCost::NONE,
                &[
                    CostPart::TAP,
                    CostPart::exile(1, Zone::Graveyard, Filter::Any),
                ],
            ),
            ManaSet::any_color(1),
        )],
        ..Face::EMPTY
    }],
);
static UNTAPPED_GRAVEYARD_OUTLET: CardDef = exiles_for_mana(
    "Untapped Graveyard Outlet",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of(
                ManaCost::NONE,
                &[CostPart::exile(1, Zone::Graveyard, Filter::Any)],
            ),
            ManaSet::any_color(1),
        )],
        ..Face::EMPTY
    }],
);
/// "{1}, Sacrifice a creature: Add {C}.": an outlet with a mana cost.
static PRICED_OUTLET: CardDef = CardDef {
    name: "Priced Outlet",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of(ManaCost::generic(1), &[SACRIFICE_A_CREATURE]),
            ManaSet::one(ManaColor::Colorless),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// Delve and convoke on one face.
static DELVING_CONVOKER: CardDef = CardDef {
    name: "Delving Convoker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        keywords: vellum_card::Keywords::DELVE.union(vellum_card::Keywords::CONVOKE),
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// Convoke with a hybrid symbol, {G/W}.
static HYBRID_CONVOKER: CardDef = CardDef {
    name: "Hybrid Convoker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        keywords: vellum_card::Keywords::CONVOKE,
        cost: vellum_card::mana("{G/W}"),
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// Improvise with a hybrid symbol, which an artifact never pays.
static HYBRID_IMPROVISER: CardDef = CardDef {
    name: "Hybrid Improviser",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        keywords: vellum_card::Keywords::IMPROVISE,
        cost: vellum_card::mana("{1}{G/W}"),
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Exile this card from your hand: Add {R}."
static HAND_MANA: CardDef = CardDef {
    name: "Hand Mana",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(EXILE_THIS, ManaSet::one(ManaColor::Red)).in_hand()],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Exile this artifact: Add {R}.", the same cost on the battlefield.
static FIELD_EXILER: CardDef = CardDef {
    name: "Field Exiler",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(EXILE_THIS, ManaSet::one(ManaColor::Red))],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Remove a charge counter from this artifact: Add one mana of any color."
static PRISM: CardDef = CardDef {
    name: "Prism",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "{T}, Remove a mining counter from this land: Add one mana of any color."
static MINE: CardDef = CardDef {
    name: "Mine",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Mining)]),
            ManaSet::any_color(1),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "{1}, Remove a charge counter from this artifact: Add {C}{C}.": a counter with a mana
/// price, which no payment pays yet.
static PRICED_PRISM: CardDef = CardDef {
    name: "Priced Prism",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        abilities: &[Ability::mana(
            Cost::of(
                ManaCost::generic(1),
                &[CostPart::remove(CounterKind::Charge)],
            ),
            ManaSet::of(ManaColor::Colorless, 2),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};
const EXILE_THIS: Cost = Cost::of_parts(&[CostPart::This(CostAction::Exile)]);
static CARDS: CardTable = CardTable::new(&[
    &FILLER,
    &HAND_BOUNCER,
    &HAND_MANA,
    &FIELD_EXILER,
    &PRISM,
    &MINE,
    &PRICED_PRISM,
    &PAID,
    &ALTAR,
    &MAKER,
    &RITE,
    &BLOODLETTER,
    &EXERT_MANA,
    &EXERT_ALONE,
    &HAND_EXILER,
    &DISCARDING_ALTAR,
    &LIFE_MANA,
    &LIFE_PETAL,
    &FORAGER,
    &TWICE_BENT,
    &FILTER_LAND,
    &KAROO,
    &OUTLET,
    &TAP_OUTLET,
    &PAIR_TAPPER,
    &PAIR_SACRIFICER,
    &PRICED_OUTLET,
    &GRAVEYARD_OUTLET,
    &UNTAPPED_GRAVEYARD_OUTLET,
    &REMEMBERER,
    &DISCARDER,
    &DELVING_CONVOKER,
    &HYBRID_CONVOKER,
    &HYBRID_IMPROVISER,
]);

fn table(card: &'static str) -> Result<GameTable, TableError> {
    GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [&[(4, "Filler")], &[(1, card)]],
    )
}

#[test]
fn a_table_holds_every_cost_the_engine_pays() {
    assert!(table("Paid").is_ok());
    assert!(table("Rite").is_ok());
    assert!(table("Altar").is_ok());
    assert!(table("Maker").is_ok());
    assert!(table("Filter Land").is_ok());
    assert!(table("Karoo").is_ok());
    assert!(table("Outlet").is_ok());
    assert!(table("Priced Outlet").is_ok());
    assert!(table("Tap Outlet").is_ok());
    assert!(table("Pair Tapper").is_ok());
    assert!(table("Graveyard Outlet").is_ok());
    assert!(table("Untapped Graveyard Outlet").is_ok());
    assert!(table("Hybrid Improviser").is_ok());
    assert!(table("Hand Mana").is_ok());
    assert!(table("Prism").is_ok());
    assert!(table("Mine").is_ok());
    assert!(table("Life Mana").is_ok());
    assert!(table("Bloodletter").is_ok());
    assert!(table("Exert Mana").is_ok());
    assert!(table("Discarding Altar").is_ok());
}

#[test]
fn a_table_accepts_hybrid_convoke_and_convoke_with_delve() {
    for card in ["Delving Convoker", "Hybrid Convoker"] {
        assert!(table(card).is_ok(), "{card}");
    }
}

/// A part no code pays would be skipped as its spell is cast or its ability activated:
/// the table is not built, whether the card is in a deck or is a token a deck's card
/// makes, and whether the part is an ability's or a spell's.
#[test]
fn a_table_refuses_a_cost_the_engine_cannot_pay() {
    let refused = |card, unpayable| Some(TableError::Cost { card, unpayable });
    assert_eq!(
        table("Hand Bouncer").err(),
        refused("Hand Bouncer", Unpayable::Part(CostPart::RETURN_THIS))
    );
    // "Exile this card from your hand" is paid.
    assert!(table("Hand Exiler").is_ok());
    // A choice of costs is paid: "{T} or {3}".
    assert!(table("Forager").is_ok());
    assert_eq!(
        table("Twice Bent").err(),
        refused("Twice Bent", Unpayable::Part(CostPart::waterbend(1)))
    );
    // An outlet taps several permanents but sacrifices only one.
    assert_eq!(
        table("Pair Sacrificer").err(),
        refused("Pair Sacrificer", Unpayable::ManaAbility)
    );
    // "Exile this artifact" is paid as the sacrifice of a source is.
    assert!(table("Field Exiler").is_ok());
    assert_eq!(
        table("Priced Prism").err(),
        refused("Priced Prism", Unpayable::ManaAbility)
    );
    assert_eq!(
        table("Exert Alone").err(),
        refused("Exert Alone", Unpayable::ManaAbility)
    );
    assert_eq!(
        table("Life Petal").err(),
        refused("Life Petal", Unpayable::ManaAbility)
    );
}

/// Spells and abilities share some cost parts and each supports some of its own.
#[test]
fn a_spell_and_an_ability_each_pay_their_own_parts() {
    const REVEAL: CostPart = CostPart::reveal(Filter::Any);
    const EXILED: CostPart = CostPart::exile(1, Zone::Hand, Filter::Any);
    const DISCARDED: CostPart = CostPart::discard(Filter::Any);
    let spell = |part: &CostPart| supports(part, CostContext::Spell);
    let activation = |part: &CostPart| supports(part, CostContext::Activation);
    let exile = CostPart::exile(1, Zone::Hand, Filter::Any);
    assert!(spell(&exile) && activation(&exile));
    // Creatures with a total power pay for crew and for teamwork.
    let powerful = CostPart::crew(2);
    assert!(spell(&powerful) && activation(&powerful));
    // Another part that takes a card from the hand could count on the same one.
    let of = |parts| ability(&activated(Cost::of_parts(parts)));
    assert_eq!(of(&[EXILED]), Ok(()));
    let refused = of(&[DISCARDED, EXILED]);
    assert_eq!(refused, Err(Unpayable::Part(EXILED)));
    for part in [
        CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: CREATURE,
                other: false,
                measure: Measure::ExactlyX,
            },
        ),
        CostPart::TAP,
        CostPart::EXERT,
        CostPart::Loyalty(1),
        CostPart::sacrifice_at_least(CREATURE, 1),
        CostPart::exile_at_least_from_graveyard(CREATURE, 1),
    ] {
        assert!(activation(&part) && !spell(&part));
    }
    // Ninjutsu's parts are an ability's, and a returned creature can pay a spell's cost too.
    for part in [
        CostPart::Life(1),
        CostPart::discard(Filter::Any),
        CostPart::discard_x(),
        CostPart::exile_x_from_graveyard(Filter::Any),
        CostPart::sacrifice_x(CREATURE),
        CostPart::exile(3, Zone::Graveyard, Filter::Any),
        CostPart::exile(1, Zone::Battlefield, Filter::Any),
        CostPart::return_to_hand(Filter::Unblocked),
        SACRIFICE_A_CREATURE,
    ] {
        assert!(activation(&part) && spell(&part));
    }
    // These steps can exile cards from a player's hand or graveyard.
    assert!(!activation(&CostPart::This(CostAction::Exile)));
    assert!(activation(&CostPart::This(CostAction::Reveal)));
    // A spell's additional cost may reveal a card its caster chooses, and so may a morph cost
    // ([`turns_up_by_reveal`]). No activated ability's does.
    assert!(!activation(&REVEAL) && spell(&REVEAL));
    let morph = CastingOption::Morph(Cost::part(&REVEAL));
    assert!(turns_up_by_reveal(&morph, &REVEAL));
    let evoke = CastingOption::Evoke {
        cost: ManaCost::NONE,
        parts: &[REVEAL],
    };
    assert!(!turns_up_by_reveal(&evoke, &REVEAL));
}

#[test]
fn a_table_refuses_an_effect_that_names_what_a_cost_took() {
    let refused = TableError::Cost {
        card: "Rememberer",
        unpayable: Unpayable::Named,
    };
    assert_eq!(table("Rememberer").err(), Some(refused));
    let refused = TableError::Cost {
        card: "Discarder",
        unpayable: Unpayable::Named,
    };
    assert_eq!(table("Discarder").err(), Some(refused));
}

/// "If the discarded card was a creature card" and "the discarded card's mana value" are kept of the
/// one card a player chose to discard, and of no other discard: two cards, or X of them.
#[test]
fn an_ability_asks_what_kind_of_card_one_discard_took() {
    const DISCARDED: Objects = Objects::Paid(CostAction::Discard);
    const ONE: Cost = Cost::of_parts(&[CostPart::discard(CREATURE)]);
    const TWO: Cost = Cost::of_parts(&[CostPart::Chosen(
        CostAction::Discard,
        Chosen {
            zone: Zone::Hand,
            filter: CREATURE,
            measure: Measure::Count(2),
            other: false,
        },
    )]);
    const X: Cost = Cost::of(vellum_card::mana("{X}"), &[CostPart::discard_x()]);
    static ONE_LIFE: Effect = gains(Amount::Fixed(1));
    static KIND: Effect = Effect::If {
        condition: Condition::Is(DISCARDED, CREATURE),
        then: &ONE_LIFE,
        otherwise: None,
    };
    static VALUE: Effect = gains(Amount::ManaValue(DISCARDED));
    static POWER: Effect = gains(Amount::Power(DISCARDED));
    static OTHER_ACTION: Effect = Effect::If {
        condition: Condition::Is(SACRIFICED, CREATURE),
        then: &ONE_LIFE,
        otherwise: None,
    };
    let of = |cost, effect| ability(&activated(cost).effect(effect));
    assert_eq!(of(ONE, &KIND), Ok(()));
    assert_eq!(of(ONE, &VALUE), Ok(()));
    assert_eq!(of(ONE, &POWER), Err(Unpayable::Named));
    assert_eq!(of(ONE, &OTHER_ACTION), Err(Unpayable::Named));
    for effect in [&KIND, &VALUE] {
        assert_eq!(of(TWO, effect), Err(Unpayable::Named));
        assert_eq!(of(X, effect), Err(Unpayable::Named));
    }
}

const SACRIFICED: Objects = Objects::Paid(CostAction::Sacrifice);
static EXILE_ONE_OR_MORE: &[CostPart] = &[CostPart::exile_at_least_from_graveyard(CREATURE, 1)];
const ONE_OR_MORE: Cost = Cost::of_parts(&[CostPart::sacrifice_at_least(CREATURE, 1)]);

const fn gains(amount: Amount) -> Effect {
    Effect::GainLife {
        player: Players::You,
        amount,
    }
}

/// Of a cost that sacrifices or exiles any number of objects, only how many is kept, and it is kept as
/// the ability's X, so the cost has none of its own.
#[test]
fn an_ability_reads_how_many_a_cost_of_any_number_took_and_nothing_else() {
    const COUNT: Amount = Amount::Count(&SACRIFICED);
    const POWER: Amount = Amount::Power(SACRIFICED);
    const EXILED: Amount = Amount::Count(&Objects::Paid(CostAction::Exile));
    static COUNTS: Effect = gains(COUNT);
    static POWERS: Effect = gains(POWER);
    static BOTH: Effect = gains(Amount::Sum(&COUNT, &POWER));
    static EXILES: Effect = gains(EXILED);
    let of = |cost, effect| ability(&activated(cost).effect(effect));
    assert_eq!(of(ONE_OR_MORE, &COUNTS), Ok(()));
    assert_eq!(of(ONE_OR_MORE, &POWERS), Err(Unpayable::Named));
    assert_eq!(of(ONE_OR_MORE, &BOTH), Err(Unpayable::Named));
    let with_x = Cost::of(vellum_card::mana("{X}"), ONE_OR_MORE.parts());
    assert_eq!(of(with_x, &COUNTS), Err(Unpayable::Named));
    // Cards exiled from a graveyard are counted the same way, by the action that took them.
    let graveyard = Cost::of_parts(EXILE_ONE_OR_MORE);
    assert_eq!(of(graveyard, &EXILES), Ok(()));
    assert_eq!(of(graveyard, &COUNTS), Err(Unpayable::Named));
    // One sacrificed creature is kept itself, and nothing counts it.
    let one = Cost::of_parts(&[SACRIFICE_A_CREATURE]);
    assert_eq!(of(one, &POWERS), Ok(()));
    assert_eq!(of(one, &COUNTS), Err(Unpayable::Named));
}

/// One X can't be bounded by two parts at once, nor by cards another part takes.
#[test]
fn an_ability_has_one_part_of_exactly_x_objects() {
    static TWO_XS: &[CostPart] = &[
        CostPart::tap_x(CREATURE),
        CostPart::exile_x_from_graveyard(CREATURE),
    ];
    static SHARED: &[CostPart] = &[
        CostPart::exile_x_from_graveyard(CREATURE),
        CostPart::exile(1, Zone::Graveyard, Filter::Any),
    ];
    static ALONE: &[CostPart] = &[CostPart::TAP, CostPart::exile_x_from_graveyard(CREATURE)];
    static TOTAL: &[CostPart] = &[
        CostPart::TAP,
        CostPart::exile_other_with_total_mana_value_x(CREATURE),
    ];
    static TOTAL_AND_X: &[CostPart] = &[
        CostPart::exile_other_with_total_mana_value_x(CREATURE),
        CostPart::exile_x_from_graveyard(CREATURE),
    ];
    let of = |parts| ability(&activated(Cost::of_parts(parts)));
    assert_eq!(of(TWO_XS), Err(Unpayable::Part(TWO_XS[1])));
    assert_eq!(of(SHARED), Err(Unpayable::Part(SHARED[1])));
    assert_eq!(of(ALONE), Ok(()));
    assert_eq!(of(TOTAL), Ok(()));
    assert_eq!(of(TOTAL_AND_X), Err(Unpayable::Part(TOTAL_AND_X[1])));
}

/// "Sacrifice a Swamp and a Forest" is one part of an activated ability's cost, which takes both
/// together. Two parts that each sacrifice a permanent could take the same one, and neither the
/// ability's effect nor its own sacrifice can name which kind a permanent stood for.
#[test]
fn an_ability_sacrifices_one_of_each_of_several_kinds_as_one_part() {
    static EACH: CostPart = CostPart::sacrifice_one_of_each(&[CREATURE, Filter::Token]);
    static ALONE: &[CostPart] = &[CostPart::TAP, EACH];
    static WITH_ITSELF: &[CostPart] = &[CostPart::SACRIFICE, EACH];
    static APART: &[CostPart] = &[SACRIFICE_A_CREATURE, CostPart::sacrifice(Filter::Token)];
    static POWERS: Effect = gains(Amount::Power(SACRIFICED));
    let of = |parts| ability(&activated(Cost::of_parts(parts)));
    assert_eq!(of(ALONE), Ok(()));
    assert_eq!(of(WITH_ITSELF), Err(Unpayable::Part(CostPart::SACRIFICE)));
    assert_eq!(of(APART), Err(Unpayable::Part(APART[1])));
    let named = activated(Cost::of_parts(ALONE)).effect(&POWERS);
    assert_eq!(ability(&named), Err(Unpayable::Named));
    assert!(!supports(&EACH, CostContext::Spell));
}

/// "Put this creature on the bottom of its owner's library" is a permanent's, of an ability that
/// chooses nothing else to pay with.
#[test]
fn a_permanent_goes_to_the_bottom_of_a_library_beside_nothing_chosen() {
    static ALONE: &[CostPart] = &[CostPart::TAP, CostPart::BOTTOM];
    static BESIDE_CHOSEN: &[CostPart] = &[SACRIFICE_A_CREATURE, CostPart::BOTTOM];
    let of = |parts| activated(Cost::of_parts(parts));
    let refused = Err(Unpayable::Part(CostPart::BOTTOM));
    assert_eq!(ability(&of(ALONE)), Ok(()));
    assert_eq!(ability(&of(ALONE).in_hand()), refused);
    assert_eq!(ability(&of(BESIDE_CHOSEN)), refused);
}

/// A spell can ask for X creatures as its additional cost or as part of flashback.
/// No other part of the same payment may take a creature counted toward X.
#[test]
fn a_spell_sacrifices_x_permanents_beside_nothing_else() {
    use vellum_card::CastingOption;
    const SACRIFICE_X: CostPart = CostPart::sacrifice_x(CREATURE);
    const fn spell(
        additional_cost: &'static [CostPart],
        casting: &'static [CastingOption],
    ) -> Face {
        Face {
            additional_cost,
            casting,
            ..Face::EMPTY
        }
    }
    const fn flashback(parts: &'static [CostPart]) -> CastingOption {
        CastingOption::Flashback {
            cost: ManaCost::generic(1),
            parts,
        }
    }
    static ALONE: [Face; 1] = [spell(&[SACRIFICE_X], &[])];
    static FOR_MANA: [Face; 1] = [spell(&[SACRIFICE_X], &[flashback(&[])])];
    static BESIDE_ANOTHER: [Face; 1] = [spell(&[SACRIFICE_X, SACRIFICE_A_CREATURE], &[])];
    static BESIDE_AN_OPTION: [Face; 1] =
        [spell(&[SACRIFICE_X], &[flashback(&[SACRIFICE_A_CREATURE])])];
    static IN_AN_OPTION: [Face; 1] = [spell(&[], &[flashback(&[SACRIFICE_X])])];
    const MIXED: &[CostPart] = &[SACRIFICE_X, SACRIFICE_A_CREATURE];
    static MIXED_OPTION: [Face; 1] = [spell(&[], &[flashback(MIXED)])];
    let of = |faces| check(&CardDef { faces, ..FILLER });
    for allowed in [&ALONE, &FOR_MANA, &IN_AN_OPTION] {
        assert_eq!(of(allowed), Ok(()));
    }
    for refused in [&BESIDE_ANOTHER, &BESIDE_AN_OPTION, &MIXED_OPTION] {
        assert_eq!(of(refused), Err(Unpayable::Part(SACRIFICE_X)));
    }
}
