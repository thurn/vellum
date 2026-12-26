// Generated from the card store by `just card header`: notes go below the end marker.
//! Dion, Bahamut's Dominant {3}{W}
//! Legendary Creature — Human Noble Knight, 3/3
//!
//! Dragonfire Dive — During your turn, Dion and other Knights you control have flying.
//! When Dion enters, create a 2/2 white Knight creature token.
//! {4}{W}{W}, {T}: Exile Dion, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery.
//!
//! Bahamut, Warden of Light
//! Legendary Enchantment Creature — Saga Dragon, 5/5
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Wings of Light — Put a +1/+1 counter on each other creature you control. Those creatures
//! gain flying until end of turn.
//! III — Gigaflare — Destroy target permanent. Exile Bahamut, then return it to the battlefield
//! (front face up).
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KNIGHT: CardDef = Token::KnightToken.card();

const FLYING: &[Modification] = &[Modification::AddKeywords(Keywords::FLYING)];

pub static CARD: CardDef = card_with_shape(
    Card::DionBahamutsDominant,
    PrintedShape::DionBahamutsDominant,
    &[
        Printed::DionBahamutsDominant
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::AnyOf(&[
                        Filter::OneOf(&Objects::This),
                        Filter::All(&[Filter::Subtype(Subtype::Knight), yours()]),
                    ])),
                    condition: Some(Condition::TurnOf(Players::You)),
                    modifications: FLYING,
                }),
                when_enters(&create_tokens(you(), &KNIGHT, 1)),
                Ability::activated(Cost::of(mana("{4}{W}{W}"), &[CostPart::TAP]))
                    .as_a_sorcery()
                    .effect(&sequence(&[exile(this()), return_transformed(those())])),
            ])
            .flavor_words(&[FlavorWord::new(0, "Dragonfire Dive")]),
        Printed::BahamutWardenOfLight
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::chapters::<1, 2>().effect(&sequence(&[
                    add_counters(
                        Objects::Other(&permanents(creature_you_control())),
                        CounterKind::PlusOne,
                        1,
                    ),
                    modify(those(), FLYING, Duration::EndOfTurn),
                ])),
                Ability::chapter(3)
                    .target(&TargetSpec::permanent(Filter::Any))
                    .effect(&sequence(&[
                        destroy(target()),
                        exile(this()),
                        put_onto_battlefield(&onto_battlefield_under(those(), you())),
                    ])),
            ])
            .flavor_words(&[
                FlavorWord::new(0, "Wings of Light"),
                FlavorWord::new(1, "Gigaflare"),
            ]),
    ],
)
.creating(&[&KNIGHT]);
