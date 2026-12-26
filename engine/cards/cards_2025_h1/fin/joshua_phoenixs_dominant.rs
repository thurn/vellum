// Generated from the card store by `just card header`: notes go below the end marker.
//! Joshua, Phoenix's Dominant {1}{R}{W}
//! Legendary Creature — Human Noble Wizard, 3/4
//!
//! When Joshua enters, discard up to two cards, then draw that many cards.
//! {3}{R}{W}, {T}: Exile Joshua, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery.
//!
//! Phoenix, Warden of Fire
//! Legendary Enchantment Creature — Saga Phoenix, 4/4
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Rising Flames — Phoenix deals 2 damage to each opponent.
//! III — Flames of Rebirth — Return any number of target creature cards with total mana value 6 or
//! less from your graveyard to the battlefield. Exile Phoenix, then return it to the battlefield
//! (front face up).
//! Flying, lifelink
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Any number of target creature cards with total mana value 6 or less from your graveyard."
const REBIRTH: TargetSpec = TargetSpec::up_to(
    u8::MAX,
    TargetKind::GraveyardCard,
    Filter::All(&[creature(), yours()]),
)
.total_at_most(Stat::ManaValue, &Amount::Fixed(6));

pub static CARD: CardDef = card_with_shape(
    Card::JoshuaPhoenixsDominant,
    PrintedShape::JoshuaPhoenixsDominant,
    &[
        Printed::JoshuaPhoenixsDominant.abilities(&[
            when_enters(&sequence(&[
                discard_up_to(you(), 2),
                Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ])),
            Ability::activated(Cost::of(mana("{3}{R}{W}"), &[CostPart::TAP]))
                .as_a_sorcery()
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
        ]),
        Printed::PhoenixWardenOfFire
            .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
            .abilities(&[
                Ability::chapters::<1, 2>().effect(&deal_damage_to(each_opponent(), 2)),
                Ability::chapter(3).target(&REBIRTH).effect(&sequence(&[
                    return_to_battlefield(target()),
                    exile(this()),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ])),
            ])
            .flavor_words(&[
                FlavorWord::new(0, "Rising Flames"),
                FlavorWord::new(1, "Flames of Rebirth"),
            ]),
    ],
);
