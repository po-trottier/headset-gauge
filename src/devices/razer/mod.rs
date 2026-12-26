mod blackshark_v3;
mod blackshark_v3_pro;

use super::Profile;

pub const PROFILES: &[Profile] = &[blackshark_v3_pro::PROFILE, blackshark_v3::PROFILE];
