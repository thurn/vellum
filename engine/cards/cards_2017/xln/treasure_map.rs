// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Map {2}
//! Artifact
//!
//! {1}, {T}: Scry 1. Put a landmark counter on this artifact. Then if there are three or more
//! landmark counters on it, remove those counters, transform this artifact, and create three
//! Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any
//! color.")
//!
//! Treasure Cove
//! Land
//!
//! (Transforms from Treasure Map.)
//! {T}: Add {C}.
//! {T}, Sacrifice a Treasure: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const THREE_LANDMARKS: Condition = Condition::Compare(
    Amount::Counters(this(), CounterKind::Landmark),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = card_with_shape(
    Card::TreasureMap,
    PrintedShape::TreasureMap,
    &[
        Printed::TreasureMap.abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            scry(you(), 1),
            add_counters(this(), CounterKind::Landmark, 1),
            if_then(
                THREE_LANDMARKS,
                &sequence(&[
                    Effect::Counters(CounterEffect::RemoveCounters {
                        objects: this(),
                        kind: Some(CounterKind::Landmark),
                        count: Amount::Counters(this(), CounterKind::Landmark),
                        up_to: false,
                    }),
                    transform(this()),
                    create_tokens(you(), &TREASURE, 3),
                ]),
            ),
        ]))]),
        Printed::TreasureCove.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Treasure)),
            ]))
            .effect(&draw(you(), 1)),
        ]),
    ],
)
.creating(&[&TREASURE]);
