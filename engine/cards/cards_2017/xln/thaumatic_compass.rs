// Generated from the card store by `just card header`: notes go below the end marker.
//! Thaumatic Compass {2}
//! Artifact
//!
//! {3}, {T}: Search your library for a basic land card, reveal it, put it into your hand, then
//! shuffle.
//! At the beginning of your end step, if you control seven or more lands, transform this artifact.
//!
//! Spires of Orazca
//! Land
//!
//! (Transforms from Thaumatic Compass.)
//! {T}: Add {C}.
//! {T}: Untap target attacking creature an opponent controls and remove it from combat.
// End of the generated card header.
// Provisional (unread 2f7c421a1a20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = card_with_shape(
    Card::ThaumaticCompass,
    PrintedShape::ThaumaticCompass,
    &[
        Printed::ThaumaticCompass
            .abilities(&[
                Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::RevealToHand,
                )),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(7),
                    ))
                    .effect(&transform(this())),
            ])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]),
        Printed::SpiresOfOrazca
            .abilities(&[
                Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
                Ability::activated(Cost::TAP)
                    .target(&TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                            Filter::Attacking,
                        ]),
                    ))
                    .effect(&sequence(&[
                        Effect::Untap(target()),
                        Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                            target(),
                        ))),
                    ])),
            ])
            .wordings(&[Wording::of(1)
                .joined(&[Join::And])
                .refers(&[(0, Reference::It)])]),
    ],
);
