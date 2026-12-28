// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrouded Lore {B}
//! Sorcery
//!
//! Target opponent chooses a card in your graveyard. You may pay {B}. If you do, repeat this
//! process except that opponent can't choose a card already chosen for Shrouded Lore. Then put the
//! last chosen card into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShroudedLore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseUntilUnpaid {
                chooser: target_player(),
                among: cards_in(Zone::Graveyard, &you(), Filter::Any),
                cost: mana("{B}"),
            }),
            return_to_hand(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LORE: &str = Card::ShroudedLore;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shrouded Lore returns the opponent's chosen card when unpaid")
            .hand(P0, &[LORE])
            .battlefield(P0, &[SWAMP, SWAMP])
            .graveyard(P0, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(LORE),
                Resolve,
                THEM.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                ME.answers(DecisionKind::YesNo, Pick::No),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
        Scenario::new("Shrouded Lore repeats when paid and excludes already chosen cards")
            .hand(P0, &[LORE])
            .battlefield(P0, &[SWAMP, SWAMP])
            .graveyard(P0, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(LORE),
                Resolve,
                THEM.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("Shrouded Lore does nothing with an empty graveyard")
            .hand(P0, &[LORE])
            .battlefield(P0, &[SWAMP, SWAMP])
            .actions(&[ME.casts(LORE), Resolve, ME.has(Zone::Graveyard, LORE, 1)]),
    ];
}
