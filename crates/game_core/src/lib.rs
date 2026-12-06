//! Deterministic-ish gameplay simulation core for Annelids 2: Future.
//!
//! This crate intentionally has no rendering dependencies.

pub mod ids;
pub mod math;
pub mod mode;
pub mod terrain;
pub mod weapon;
pub mod worm;
pub mod projectile;
pub mod world;

pub use ids::*;
pub use math::*;
pub use mode::*;
pub use terrain::*;
pub use weapon::*;
pub use worm::*;
pub use projectile::*;
pub use world::*;
