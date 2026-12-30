// Generated from the card store by `just card header`: notes go below the end marker.
//! Holy Avenger {2}{W}
//! Artifact — Equipment
//!
//! Equipped creature has double strike.
//! Whenever equipped creature deals combat damage, you may put an Aura card from your hand onto the
//! battlefield attached to it.
//! Equip {2}{W}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static AURA: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::CouldEnchant(&Objects::TriggeredOn),
]);

pub static CARD: CardDef = Printed::HolyAvenger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Anything,
        ))
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &Players::You, AURA),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_attached(
                &onto_battlefield(those()),
                &Filter::OneOf(&Objects::TriggeredOn),
            ),
        ])),
        Ability::equip(mana("{2}{W}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AVENGER: &str = Card::HolyAvenger;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each strike of the equipped creature may put an Aura on it")
                .interaction(&[Card::HolyStrength, Card::HolyStrength, Card::WildGrowth])
                .hand(P0, &[AVENGER, Card::HolyStrength, Card::WildGrowth])
                .hand(P1, &[Card::HolyStrength])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Prop::Vanilla,
                        Prop::Flier,
                    ],
                )
                .actions(&[
                    ME.casts(AVENGER),
                    Resolve,
                    ME.activates(AVENGER, 2),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::FirstStrikeDamage),
                    ME.passes(),
                    ME.picks_up_to(Card::HolyStrength),
                    ME.pt(Prop::Vanilla, 3, 3),
                    advance_to(1, TurnStep::CombatDamage),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(15),
                ]),
        ];
}
