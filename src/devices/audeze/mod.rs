mod maxwell;
mod maxwell_2;

use super::Profile;

pub const PROFILES: &[Profile] = &[maxwell::PROFILE, maxwell_2::PROFILE];
