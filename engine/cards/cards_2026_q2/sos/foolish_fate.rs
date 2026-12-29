// Generated from the card store by `just card header`: notes go below the end marker.
//! Foolish Fate {2}{B}
//! Instant
//!
//! Destroy target creature.
//! Infusion — If you gained life this turn, that creature's controller loses 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoolishFate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            if_then(you_gained_life_at_least(1), &lose_life(its_controller(), 3)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::last(0, "Infusion")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("after you gain life, the destroyed creature's controller loses 3 life")
                .interaction(&[Card::Revitalize])
                .battlefield(
                    P0,
                    &[
                        Prop::Vanilla,
                        Card::Plains,
                        Card::Plains,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .hand(P0, &[Card::Revitalize, Card::FoolishFate])
                .actions(&[
                    ME.casts(Card::Revitalize),
                    Resolve,
                    ME.casts(Card::FoolishFate),
                    ME.targets(Prop::GreenCreature),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                    THEM.life(17),
                    ME.life(23),
                ]),
        ];
}
