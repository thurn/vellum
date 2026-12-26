//! Describing the original and new recipients of redirected damage.

use super::{Ctx, DamageMatch, Filter, Kind, Objects, Recipients};

impl Ctx {
    /// "All damage that would be dealt to you and other permanents you control is dealt to this
    /// creature instead" ([`crate::Rewrite::DealtTo`]).
    pub(in crate::render) fn redirected_damage(
        &mut self,
        matching: DamageMatch,
        instead: Objects,
    ) -> String {
        let instead = self.objects(instead);
        self.redirected_damage_to(matching, &instead)
    }

    /// [`Ctx::redirected_damage`], with whom it is dealt to instead already worded.
    pub(super) fn redirected_damage_to(&mut self, matching: DamageMatch, instead: &str) -> String {
        let whom = match matching.to {
            None => "players and permanents".to_owned(),
            Some(Recipients::Players(players) | Recipients::PlayersWho(players, _)) => {
                self.player(players)
            }
            Some(Recipients::Permanents(objects) | Recipients::AttackedBy(objects)) => {
                self.counted_objects(objects)
            }
            Some(Recipients::TargetAndCreatures(spec)) => self.target_and_creatures(spec),
            Some(Recipients::Both(players, objects)) => {
                let permanents = self.counted_objects(objects);
                format!("{} and {permanents}", self.player(players))
            }
        };
        let source = if matching.source == Filter::Any {
            String::new()
        } else {
            let source = self.noun(matching.source, Kind::Source);
            format!(" by {}", source.plural(Kind::Source))
        };
        let damage = match matching.combat {
            None => "damage",
            Some(true) => "combat damage",
            Some(false) => "noncombat damage",
        };
        format!("all {damage} that would be dealt to {whom}{source} is dealt to {instead} instead")
    }
}
