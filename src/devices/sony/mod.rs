mod inzone_h5;
mod inzone_h9_ii;

use super::Profile;

pub const PROFILES: &[Profile] = &[inzone_h5::PROFILE, inzone_h9_ii::PROFILE];
