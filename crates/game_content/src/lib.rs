//! Data-driven content definitions for Annelids 2: Future.

use game_core::WeaponDef;

pub fn default_weapons() -> Vec<WeaponDef> {
    vec![WeaponDef::bazooka(), WeaponDef::grenade(), WeaponDef::shotgun()]
}
