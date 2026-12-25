// Generated from the card store by `just card header`: notes go below the end marker.
//! Planewide Celebration {5}{G}{G}
//! Sorcery
//!
//! Choose four. You may choose the same mode more than once.
//! • Create a 2/2 Citizen creature token that's all colors.
//! • Return target permanent card from your graveyard to your hand.
//! • Proliferate.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (unread 4589184844f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Planewide Celebration
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::PlanewideCelebration
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(4),
            &[
                Mode::new(&create_tokens(you(), &CITIZEN, 1), &[]),
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::Whose(&Players::You),
                        ]),
                    )],
                ),
                Mode::new(&Effect::Proliferate, &[]),
                Mode::new(&gain_life(you(), 4), &[]),
            ],
        )
        .repeating(),
    )])
    .card()
    .creating(&[&CITIZEN]);
