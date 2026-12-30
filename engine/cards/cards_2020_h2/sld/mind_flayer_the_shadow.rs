// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Flayer, the Shadow {4}{B}{B}{B}
//! Legendary Enchantment Creature — Horror, 9/9
//!
//! Mind Flayer, the Shadow isn't a creature unless you control three or more permanents you don't
//! own.
//! At the beginning of your end step, exile the bottom card of each opponent's library face down.
//! For as long as those cards remain exiled, you may look at them, you may cast permanent spells
//! from among them, and you may spend mana as though it were mana of any color to cast those
//! spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNOWNED_PERMANENTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Whose(&Players::You),
    Filter::InZone(Zone::Battlefield),
    Filter::Not(&Filter::Owned(&Players::You)),
]));

pub static CARD: CardDef = Printed::MindFlayerTheShadow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&UNOWNED_PERMANENTS),
                Comparison::LessThan,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: bottom_of_library(&Players::EachOpponent, &Amount::Fixed(1)),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN
                    .spells(&Filter::Types(Types::PERMANENT))
                    .any_color(),
            ),
        ])),
    ])
    .card();
