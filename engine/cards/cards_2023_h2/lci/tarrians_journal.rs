// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarrian's Journal {1}{B}
//! Legendary Artifact — Book
//!
//! {T}, Sacrifice another artifact or creature: Draw a card. Activate only as a sorcery.
//! {2}, {T}, Discard your hand: Transform Tarrian's Journal.
//!
//! The Tomb of Aclazotz
//! Legendary Land — Cave
//!
//! (Transforms from Tarrian's Journal.)
//! {T}: Add {B}.
//! {T}: You may cast a creature spell from your graveyard this turn. If you do, it enters with a
//! finality counter on it and is a Vampire in addition to its other types. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TarriansJournal,
    PrintedShape::TarriansJournal,
    &[
        Printed::TarriansJournal.abilities(&[
            Ability::activated(Cost::of(
                ManaCost::NONE,
                &[
                    CostPart::TAP,
                    CostPart::sacrifice_another(Filter::Types(
                        Types::ARTIFACT.union(Types::CREATURE),
                    )),
                ],
            ))
            .effect(&draw(you(), 1))
            .as_a_sorcery(),
            Ability::activated(Cost::of(
                mana("{2}"),
                &[CostPart::TAP, CostPart::DiscardHand],
            ))
            .effect(&transform(this())),
        ]),
        Printed::TheTombOfAclazotz.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
            Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP])).effect(
                &Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::CastOnceFromGraveyard {
                            spells: creature(),
                            enters_with: Some(CounterKind::Finality),
                            changed: &[Modification::AddSubtypeWord(
                                vellum_card::SubtypeWord::new(Subtype::Vampire),
                            )],
                        },
                        when: When::AsUsual,
                    },
                    duration: Duration::EndOfTurn,
                },
            ),
        ]),
    ],
);
