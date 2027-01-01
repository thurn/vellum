// Generated from the card store by `just card header`: notes go below the end marker.
//! Baithook Angler {1}{U}
//! Creature — Human Peasant, 2/1
//!
//! Disturb {1}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Hook-Haunt Drifter
//! Creature — Spirit, 1/2
//!
//! Flying
//! If Hook-Haunt Drifter would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BaithookAngler,
    PrintedShape::BaithookAngler,
    &[
        Printed::BaithookAngler.casting(&[CastingOption::Disturb(mana("{1}{U}"))]),
        Printed::HookHauntDrifter
            .keywords(Keywords::FLYING)
            .abilities(&[exile_this_instead_of_graveyard()])
            .casting(&[CastingOption::Disturb(mana("{1}{U}"))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGLER: &str = Card::BaithookAngler;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Disturb casts Hook-Haunt Drifter from the graveyard")
            .battlefield(P0, &[Card::Island, Card::Island])
            .graveyard(P0, &[ANGLER])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: ANGLER,
                    face: FaceIx::BACK,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.pt(Card::HookHauntDrifter, 1, 2),
                ME.controls(ANGLER, 0),
            ]),
        Scenario::new("A destroyed Hook-Haunt Drifter is exiled instead")
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .graveyard(P0, &[ANGLER])
            .hand(P0, &[Card::Murder])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: ANGLER,
                    face: FaceIx::BACK,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                ME.controls(Card::HookHauntDrifter, 0),
                ME.has(Zone::Graveyard, ANGLER, 0),
                ME.has(Zone::Exile, ANGLER, 1),
            ]),
    ];
}
