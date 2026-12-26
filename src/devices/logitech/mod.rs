mod astro_a50_gen_5;
mod astro_a50_x;

use super::Profile;

pub const PROFILES: &[Profile] = &[astro_a50_x::PROFILE, astro_a50_gen_5::PROFILE];
