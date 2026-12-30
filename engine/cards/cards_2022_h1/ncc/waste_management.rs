// Generated from the card store by `just card header`: notes go below the end marker.
//! Waste Management {2}{B}
//! Instant
//!
//! Kicker {3}{B} (You may pay an additional {3}{B} as you cast this spell.)
//! Exile up to two target cards from a single graveyard. If this spell was kicked, instead exile
//! target player's graveyard. Create a 2/2 black Rogue creature token for each creature card exiled
//! this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARDS_EXILED: Amount = Amount::Count(&matching(&Objects::ExiledThisWay, creature()));

static ROGUE: CardDef = Token::RogueToken.card();

pub static CARD: CardDef = Printed::WasteManagement
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any)
                .same_owner()
                .unless_paid(CastingKind::Kicker),
            TargetSpec::player().if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            if_else(
                Condition::Paid(CastingKind::Kicker),
                &exile(graveyard_of(&Players::Target(vellum_card::SpecIx::new(1)))),
                &exile(target()),
            ),
            create_tokens_arriving(you(), &ROGUE, CREATURE_CARDS_EXILED, Arrival::NONE),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::WasteManagement;
    const BEAR: &str = Prop::GreenCreature;
    const ROGUE: &str = Token::RogueToken.name;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Waste Management kicked exiles the whole graveyard")
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Swamp; 7])
            .graveyard(P1, &[BEAR, BEAR, BEAR, Card::Forest])
            .actions(&[
                KICKED,
                ME.targets_player(Player(P1)),
                Resolve,
                ME.controls(ROGUE, 3),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        Scenario::new("Waste Management unkicked counts only the creature cards it exiled")
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Swamp; 3])
            .graveyard(P1, &[BEAR, BEAR, BEAR, Card::Forest])
            .actions(&[
                ME.casts(SPELL),
                ME.target_count(2),
                ME.targets(BEAR),
                ME.targets(Card::Forest),
                Resolve,
                ME.controls(ROGUE, 1),
                THEM.has_cards(Zone::Graveyard, 2),
            ]),
    ];
}
