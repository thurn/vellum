// Generated from the card store by `just card header`: notes go below the end marker.
//! Huatli, Poet of Unity {2}{G}
//! Legendary Creature — Human Warrior Bard, 2/3
//!
//! When Huatli enters, search your library for a basic land card, reveal it, put it into your hand,
//! then shuffle.
//! {3}{R/W}{R/W}: Exile Huatli, then return her to the battlefield transformed under her owner's
//! control. Activate only as a sorcery.
//!
//! Roar of the Fifth People
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Create two 3/3 green Dinosaur creature tokens.
//! II — This Saga gains "Creatures you control have '{T}: Add {R}, {G}, or {W}.'"
//! III — Search your library for a Dinosaur card, reveal it, put it into your hand, then shuffle.
//! IV — Dinosaurs you control gain double strike and trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DINOSAUR: CardDef = Token::DinosaurTokenG.card();

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

/// "{R}, {G}, or {W}".
const NAYA: ManaSet = ManaSet {
    colors: (1 << ManaColor::Red.index())
        | (1 << ManaColor::Green.index())
        | (1 << ManaColor::White.index()),
    amount: 1,
};

pub static CARD: CardDef = card_with_shape(
    Card::HuatliPoetOfUnity,
    PrintedShape::HuatliPoetOfUnity,
    &[
        Printed::HuatliPoetOfUnity.abilities(&[
            when_enters(&search(you(), BASIC_LAND, Found::RevealToHand)),
            Ability::activated(Cost::mana(mana("{3}{R/W}{R/W}")))
                .as_a_sorcery()
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
        ]),
        Printed::RoarOfTheFifthPeople
            .abilities(&[
                Ability::chapter(1).effect(&create_tokens(you(), &DINOSAUR, 2)),
                Ability::chapter(2).effect(&modify(
                    this(),
                    &[Modification::grant(0)],
                    Duration::Indefinite,
                )),
                Ability::chapter(3).effect(&search(
                    you(),
                    Filter::Subtype(Subtype::Dinosaur),
                    Found::RevealToHand,
                )),
                Ability::chapter(4).effect(&modify(
                    permanents(Filter::All(&[Filter::Subtype(Subtype::Dinosaur), yours()])),
                    &[Modification::AddKeywords(
                        Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE),
                    )],
                    Duration::EndOfTurn,
                )),
            ])
            .grants(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(creature_you_control()),
                    condition: None,
                    modifications: &[Modification::grant(1)],
                }),
                Ability::mana(Cost::TAP, NAYA),
            ]),
    ],
)
.creating(&[&DINOSAUR]);
