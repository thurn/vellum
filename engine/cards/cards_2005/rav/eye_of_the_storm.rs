// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of the Storm {5}{U}{U}
//! Enchantment
//!
//! Whenever a player casts an instant or sorcery card, exile it. Then that player copies each
//! instant or sorcery card exiled with this enchantment. For each copy, the player may cast the
//! copy without paying its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A card cast as an Adventure is a creature card once it is exiled, so it is not copied.
const EXILED: Objects = Objects::Matching(&exiled_with_this(), instant_or_sorcery());

pub static CARD: CardDef = Printed::EyeOfTheStorm
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::All(&[instant_or_sorcery(), represented_by_card()]),
    ))
    .effect(&sequence(&[
        exile_linked(Objects::TriggeredOnIn(Zone::Stack)),
        may_cast_any_number_of_copies(that_player(), EXILED, &CastTerms::FREE),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EYE: &str = Card::EyeOfTheStorm;
    const BOLT: &str = Card::LightningBolt;
    const GROWTH: &str = Card::GiantGrowth;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player casts a card. The second one copies both, whoever owns them, in the order they
        // choose. No copy triggers the enchantment again.
        Scenario::new("Eye of the Storm lets the player who cast a card cast every copy")
            .interaction(&[BOLT, GROWTH])
            .battlefield(P0, &[EYE, Card::Forest, Prop::Vanilla])
            .battlefield(P1, &[Card::Mountain, Prop::GreenCreature])
            .hand(P0, &[GROWTH])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Prop::Vanilla),
                stack(2),
                Resolve,
                ME.has(Zone::Exile, GROWTH, 1),
                ME.chooses(DecisionKind::CastOffer, GROWTH),
                ME.targets(Prop::Vanilla),
                stack(1),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 4),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                stack(2),
                Resolve,
                THEM.has(Zone::Exile, BOLT, 1),
                THEM.deciding(DecisionKind::CastOffer, 3),
                THEM.chooses(DecisionKind::CastOffer, BOLT),
                THEM.targets_player(ME),
                THEM.chooses(DecisionKind::CastOffer, GROWTH),
                THEM.targets(Prop::GreenCreature),
                stack(2),
                Resolve,
                THEM.pt(Prop::GreenCreature, 5, 5),
                Resolve,
                ME.life(17),
                stack(0),
            ]),
        // The opponent's resolves first and exiles the spell, and you cast from it. Yours has nothing
        // left to exile, and still offers the card that it exiled before.
        Scenario::new("A second Eye of the Storm copies its own cards once the spell is gone")
            .interaction(&[BOLT, GROWTH])
            .permanents(
                P0,
                &[
                    Permanent::new(EYE).exiled_with(&[GROWTH]),
                    Permanent::new(Card::Mountain),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .permanents(P1, &[Permanent::new(EYE).exiled_with(&[GROWTH])])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(3),
                Resolve,
                ME.has(Zone::Exile, BOLT, 1),
                ME.deciding(DecisionKind::CastOffer, 3),
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                Resolve,
                THEM.life(17),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, GROWTH),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 4),
                stack(0),
            ]),
    ];
}
