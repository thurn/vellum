// Generated from the card store by `just card header`: notes go below the end marker.
//! Jill, Shiva's Dominant {2}{U}
//! Legendary Creature — Human Noble Warrior, 2/2
//!
//! When Jill enters, return up to one other target nonland permanent to its owner's hand.
//! {3}{U}{U}, {T}: Exile Jill, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery.
//!
//! Shiva, Warden of Ice
//! Legendary Enchantment Creature — Saga Elemental, 4/5
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Mesmerize — Target creature can't be blocked this turn.
//! III — Cold Snap — Tap all lands your opponents control. Exile Shiva, then return it to the
//! battlefield (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JillShivasDominant,
    PrintedShape::JillShivasDominant,
    &[
        Printed::JillShivasDominant.abilities(&[
            when_enters(&return_to_hand(target()))
                .target(&TargetSpec::permanent(nonland()).other().optional()),
            Ability::activated(Cost::of(mana("{3}{U}{U}"), &[CostPart::TAP]))
                .as_a_sorcery()
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
        ]),
        Printed::ShivaWardenOfIce
            .abilities(&[
                Ability::chapters::<1, 2>()
                    .target(&TargetSpec::creature())
                    .effect(&change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::BeBlocked(target()),
                            when: When::AsUsual,
                        },
                        Duration::EndOfTurn,
                    )),
                Ability::chapter(3).effect(&sequence(&[
                    Effect::Tap(permanents(Filter::All(&[
                        land(),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                    exile(this()),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ])),
            ])
            .flavor_words(&[
                FlavorWord::new(0, "Mesmerize"),
                FlavorWord::new(1, "Cold Snap"),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = "Shiva, Warden of Ice";
    const STEAL: &str = Card::StealEnchantment;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Shiva returns as Jill to the player who controlled chapter III")
                .interaction(&[STEAL])
                .at(1, P0, TurnStep::PrecombatMain)
                .hand(P0, &[STEAL])
                .battlefield(P0, &[Card::Island; 2])
                .permanents(
                    P1,
                    &[Permanent::new(Card::JillShivasDominant)
                        .transformed()
                        .counters(CounterKind::Lore, 2)],
                )
                .library(P0, &[Card::Island; 2])
                .library(P1, &[Card::Island; 2])
                .actions(&[
                    ME.casts(STEAL),
                    Resolve,
                    ME.controls(SAGA, 1),
                    advance_to(3, TurnStep::PrecombatMain),
                    Resolve,
                    ME.controls(SAGA, 0),
                    ME.controls(Card::JillShivasDominant, 1),
                    THEM.controls(Card::JillShivasDominant, 0),
                ]),
        ];
}
