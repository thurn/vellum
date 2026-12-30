// Generated from the card store by `just card header`: notes go below the end marker.
//! Illithid Harvester {4}{U}
//! Creature — Horror, 4/4
//!
//! Ceremorphosis — When this creature enters, turn any number of target tapped nontoken creatures
//! face down. They're 2/2 Horror creatures.
//!
//! Plant Tadpoles {X}{U}{U}
//! Sorcery — Adventure
//!
//! Tap X target creatures. They don't untap during their controllers' next untap steps. (Then exile
//! this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::IllithidHarvester,
    PrintedShape::IllithidHarvester,
    &[
        Printed::IllithidHarvester
            .abilities(&[when_enters(&Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::TurnFaceDownAs(
                    target(),
                    FaceDownWay::TypedCreature(Subtype::Horror),
                ),
            )))
            .target(
                &TargetSpec::permanent(Filter::All(&[creature(), Filter::Tapped, nontoken()]))
                    .range(0, u8::MAX),
            )])
            .flavor_words(&[FlavorWord::new(0, "Ceremorphosis")]),
        Printed::PlantTadpoles
            .abilities(&[Ability::spell()
                .target(&TargetSpec::exactly_x(TargetKind::Permanent, creature()))
                .effect(&sequence(&[
                    Effect::Tap(target()),
                    skip_next_untap(target()),
                ]))])
            .wordings(&[Wording::of(0).says_each_controller()]),
    ],
);
