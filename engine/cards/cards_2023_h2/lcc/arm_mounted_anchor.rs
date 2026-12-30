// Generated from the card store by `just card header`: notes go below the end marker.
//! Arm-Mounted Anchor {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has menace.
//! Whenever equipped creature deals combat damage to a player, draw two cards. Then discard two
//! cards unless you discard a Pirate card.
//! Equip {2}. This ability costs {2} less to activate if you have one or fewer cards in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EQUIPPED_HITS: Trigger = Trigger::deals_damage(
    vellum_card::Subject::AttachedTo,
    vellum_card::Dealing::Combat,
    vellum_card::DealtTo::Player,
);
static FEW_CARDS: ActivationReduction = ActivationReduction {
    mana: mana("{2}"),
    condition: Condition::Compare(
        Amount::Count(&hand_of(&Players::You)),
        Comparison::AtMost,
        Amount::Fixed(1),
    ),
};

pub static CARD: CardDef = Printed::ArmMountedAnchor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&EQUIPPED_HITS).effect(&sequence(&[
            draw(you(), 2),
            unless(
                &discard(you(), 2),
                you(),
                Cost::part(&CostPart::discard(Filter::Subtype(Subtype::Pirate))),
            ),
        ])),
        Ability::equip(mana("{2}")).costs_less_mana_if(&FEW_CARDS),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANCHOR: &str = Card::ArmMountedAnchor;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("with one card in hand, equip is free and a non-Pirate costs two cards")
                .battlefield(P0, &[ANCHOR, BEARS])
                .hand(P0, &[Card::Forest])
                .library(P0, &[Card::Island, Card::Plains])
                .actions(&[
                    ME.activates(ANCHOR, 2),
                    Resolve,
                    ME.pt(BEARS, 4, 4),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEARS),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    ME.picks(Card::Forest),
                    ME.picks(Card::Island),
                    ME.has_cards(Zone::Hand, 1),
                    ME.has_cards(Zone::Graveyard, 2),
                ]),
        ];
}
