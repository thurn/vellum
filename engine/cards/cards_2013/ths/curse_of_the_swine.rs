// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Swine {X}{U}{U}
//! Sorcery
//!
//! Exile X target creatures. For each creature exiled this way, its controller creates a 2/2 green
//! Boar creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Curse of the Swine
static BOAR: CardDef = Token::BoarToken.card();

pub static CARD: CardDef = Printed::CurseOfTheSwine
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            // The exiled cards, since an exiled creature is no longer the target it was.
            for_each_object(
                those(),
                &create_tokens(controller_of(Objects::Each), &BOAR, 1),
            ),
        ]))])
    .card()
    .creating(&[&BOAR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each exiled creature's controller gets a Boar")
                .hand(P0, &[Card::CurseOfTheSwine])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Prop::GreenCreature,
                    ],
                )
                .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
                .actions(&[
                    ME.casts(Card::CurseOfTheSwine),
                    ME.x(2),
                    ME.targets(Prop::GreenCreature),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.controls(Prop::GreenCreature, 0),
                    THEM.controls(Prop::Vanilla, 0),
                    THEM.controls(Prop::Flier, 1),
                    ME.controls("Boar Token", 1),
                    THEM.controls("Boar Token", 1),
                ]),
        ];
}
