use crate::prelude::*;

pub static CARD: CardDef = Printed::MutalithVortexBeast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::flip_for_opponents(
            &Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
            &deal_damage_to(Players::Unpaid, 3),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Warp Vortex")])
    .card();
