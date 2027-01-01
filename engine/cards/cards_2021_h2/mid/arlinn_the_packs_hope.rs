// Generated from the card store by `just card header`: notes go below the end marker.
//! Arlinn, the Pack's Hope {2}{R}{G}
//! Legendary Planeswalker — Arlinn, loyalty 4
//!
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//! +1: Until your next turn, you may cast creature spells as though they had flash, and each
//! creature you control enters with an additional +1/+1 counter on it.
//! −3: Create two 2/2 green Wolf creature tokens.
//!
//! Arlinn, the Moon's Fury
//! Legendary Planeswalker — Arlinn, loyalty 4
//!
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
//! +2: Add {R}{G}.
//! 0: Until end of turn, Arlinn becomes a 5/5 Werewolf creature with trample, indestructible, and
//! haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOLF: CardDef = Token::WolfTokenG.card();

/// "You may cast creature spells as though they had flash."
static CREATURES_WITH_FLASH: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
    when: When::AsInstant,
};

/// The effect of 0 replaces her card type, so she is no planeswalker while it lasts and damage
/// removes no loyalty from her.
pub static CARD: CardDef = card_with_shape(
    Card::ArlinnThePacksHope,
    PrintedShape::ArlinnThePacksHope,
    &[
        Printed::ArlinnThePacksHope.abilities(&[
            Ability::daybound(),
            Ability::loyalty(1).effect(&sequence(&[
                change_rule(&CREATURES_WITH_FLASH, Duration::UntilYourNextTurn),
                replace_until(
                    &Replacement::others_enter_with_counters(
                        &creature_you_control(),
                        CounterKind::PlusOne,
                        &Amount::Fixed(1),
                    ),
                    Duration::UntilYourNextTurn,
                ),
            ])),
            Ability::loyalty(-3).effect(&create_tokens(you(), &WOLF, 2)),
        ]),
        Printed::ArlinnTheMoonsFury.abilities(&[
            Ability::nightbound(),
            Ability::loyalty(2).effect(&sequence(&[
                add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
                add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
            ])),
            Ability::loyalty(0).effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Werewolf),
                    Modification::AddKeywords(
                        Keywords::TRAMPLE
                            .union(Keywords::INDESTRUCTIBLE)
                            .union(Keywords::HASTE),
                    ),
                ],
                Duration::EndOfTurn,
            )),
        ]),
    ],
)
.creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARLINN: &str = Card::ArlinnThePacksHope;
    const FURY: &str = "Arlinn, the Moon's Fury";
    const BEAR: &str = Prop::GreenCreature;
    const PLUS_ONE: CounterKind = CounterKind::PlusOne;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature cast in the opponent's turn enters with a counter, and so does nothing the
        // opponent casts. The creature that was there gets none.
        Scenario::new("Arlinn's +1 gives creatures flash and a counter until your next turn")
            .day()
            .permanents(
                P0,
                &[
                    Permanent::new(ARLINN),
                    Permanent::new(Prop::Vanilla).sick(),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                ],
            )
            .hand(P0, &[BEAR, BEAR])
            .library(P0, &[Card::Forest; 3])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[BEAR])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.activates(ARLINN, 1),
                Resolve,
                ME.has_loyalty(ARLINN, 5),
                ME.casts(BEAR),
                Resolve,
                ME.pt(BEAR, 3, 3),
                ME.counters(Prop::Vanilla, PLUS_ONE, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BEAR),
                Resolve,
                THEM.pt(BEAR, 2, 2),
                THEM.passes(),
                // Nobody can respond, so it resolves as both players pass silently.
                ME.casts(BEAR),
                ME.counters(BEAR, PLUS_ONE, 1),
                ME.controls(BEAR, 2),
            ]),
        Scenario::new("Arlinn's −3 makes two Wolves")
            .day()
            .battlefield(P0, &[ARLINN])
            .actions(&[
                ME.activates(ARLINN, 2),
                Resolve,
                ME.has_loyalty(ARLINN, 1),
                ME.controls("Wolf Token", 2),
                ME.token_pt("Wolf Token", 2, 2),
            ]),
        Scenario::new("Arlinn, the Moon's Fury adds {R}{G}")
            .night()
            .permanents(P0, &[Permanent::new(ARLINN).transformed()])
            .actions(&[
                ME.activates(FURY, 1),
                Resolve,
                ME.has_loyalty(FURY, 6),
                ME.mana(ManaColor::Red, 1),
                ME.mana(ManaColor::Green, 1),
            ]),
        Scenario::new("Arlinn, the Moon's Fury attacks as a 5/5 with trample")
            .night()
            .permanents(P0, &[Permanent::new(ARLINN).transformed()])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(FURY, 2),
                Resolve,
                ME.creature(FURY, true),
                ME.pt(FURY, 5, 5),
                ME.has_subtype(FURY, Subtype::Werewolf, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FURY),
                // 5 damage tramples over a creature with toughness 1.
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.has_loyalty(FURY, 4),
            ]),
    ];
}
