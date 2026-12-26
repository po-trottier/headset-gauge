mod cloud_iii;
mod cloud_iii_s;

use super::Profile;

pub const PROFILES: &[Profile] = &[cloud_iii_s::PROFILE, cloud_iii::PROFILE];
