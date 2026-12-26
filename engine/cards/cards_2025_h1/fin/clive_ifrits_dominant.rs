// Generated from the card store by `just card header`: notes go below the end marker.
//! Clive, Ifrit's Dominant {4}{R}{R}
//! Legendary Creature — Human Noble Warrior, 5/5
//!
//! When Clive enters, you may discard your hand, then draw cards equal to your devotion to red.
//! (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)
//! {4}{R}{R}, {T}: Exile Clive, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery.
//!
//! Ifrit, Warden of Inferno
//! Legendary Enchantment Creature — Saga Demon, 9/9
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Lunge — Ifrit fights up to one other target creature.
//! II, III — Brimstone — Add {R}{R}{R}{R}. If Ifrit has three or more lore counters on it, exile
//! it, then return it to the battlefield (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Discard your hand, then draw cards equal to your devotion to red."
static NEW_HAND: Effect = sequence(&[
    Effect::Discard {
        player: you(),
        count: Amount::Count(&hand_of(&Players::You)),
    },
    Effect::Draw {
        player: you(),
        count: Amount::Devotion {
            players: Players::You,
            colors: Colors::RED,
        },
    },
]);

pub static CARD: CardDef = card_with_shape(
    Card::CliveIfritsDominant,
    PrintedShape::CliveIfritsDominant,
    &[
        Printed::CliveIfritsDominant.abilities(&[
            when_enters(&may(you(), &NEW_HAND)),
            Ability::activated(Cost::of(mana("{4}{R}{R}"), &[CostPart::TAP]))
                .as_a_sorcery()
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
        ]),
        Printed::IfritWardenOfInferno
            .abilities(&[
                Ability::chapter(1)
                    .target(&TargetSpec::creature().other().optional())
                    .effect(&fight(this(), target())),
                Ability::chapters::<2, 3>().effect(&sequence(&[
                    add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(4)),
                    if_then(
                        Condition::Compare(
                            Amount::Counters(Objects::This, CounterKind::Lore),
                            Comparison::AtLeast,
                            Amount::Fixed(3),
                        ),
                        &sequence(&[
                            exile(this()),
                            put_onto_battlefield(&onto_battlefield_under(those(), you())),
                        ]),
                    ),
                ])),
            ])
            .flavor_words(&[FlavorWord::new(0, "Lunge"), FlavorWord::new(1, "Brimstone")]),
    ],
);
