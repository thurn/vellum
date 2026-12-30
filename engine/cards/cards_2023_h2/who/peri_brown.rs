// Generated from the card store by `just card header`: notes go below the end marker.
//! Peri Brown {3}{W}
//! Legendary Creature — Human, 2/3
//!
//! The first historic spell you cast each turn has convoke. (Your creatures can help cast it. Each
//! creature you tap while casting it pays for {1} or one mana of that creature's color.)
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeriBrown
    .abilities(&[
        Ability::rule_change(&RuleChange::first_spell_pays_with(
            Filter::Historic,
            Keywords::CONVOKE,
        )),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PERI: &str = Card::PeriBrown;
    const BEARS: &str = Prop::GreenCreature;
    const THOPTER: &str = Prop::ColorlessCreature;
    const STONE: &str = Card::MindStone;

    const fn can_cast(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // {2} is paid by two creatures, and Peri may be one of them.
        Scenario::new("creatures pay for the first historic spell")
            .interaction(&[STONE])
            .battlefield(P0, &[PERI, BEARS])
            .hand(P0, &[STONE])
            .actions(&[
                ME.casts(STONE),
                ME.chooses(DecisionKind::ManaPayment, PERI),
                ME.tapped(PERI, 1),
                ME.tapped(BEARS, 1),
                Resolve,
                ME.controls(STONE, 1),
            ]),
        Scenario::new("the second historic spell of a turn has no convoke")
            .interaction(&[STONE])
            .battlefield(P0, &[PERI, BEARS])
            .hand(P0, &[THOPTER, STONE])
            .actions(&[
                can_cast(STONE, true),
                ME.casts(THOPTER),
                can_cast(STONE, false),
                Resolve,
                can_cast(STONE, false),
            ]),
        // One Forest and a creature could pay {1}{G} with convoke, and do pay {2}.
        Scenario::new("a spell that is not historic can't be paid for with creatures")
            .interaction(&[STONE])
            .battlefield(P0, &[PERI, Card::Forest])
            .hand(P0, &[BEARS, STONE])
            .actions(&[can_cast(BEARS, false), can_cast(STONE, true)]),
        // Grizzly Bears is no historic spell, so it has no convoke and Mind Stone still does.
        Scenario::new("a spell that is not historic does not use up the convoke")
            .interaction(&[STONE])
            .battlefield(P0, &[PERI, Prop::Vanilla, Card::Forest, Card::Forest])
            .hand(P0, &[BEARS, STONE])
            .actions(&[
                ME.casts(BEARS),
                ME.tapped(Card::Forest, 2),
                Resolve,
                can_cast(STONE, true),
            ]),
    ];
}
