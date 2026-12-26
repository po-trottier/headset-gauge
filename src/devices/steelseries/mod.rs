mod arctis_nova_3p;
mod arctis_nova_3x;
mod arctis_nova_5;
mod arctis_nova_7;
mod arctis_nova_7_gen_2;
mod arctis_nova_7p;
mod arctis_nova_7x;
mod arctis_nova_pro_omni;

use super::Profile;

pub const PROFILES: &[Profile] = &[
    arctis_nova_7::COARSE,
    arctis_nova_7::PERCENTAGE,
    arctis_nova_7p::COARSE,
    arctis_nova_7p::PERCENTAGE,
    arctis_nova_7x::COARSE,
    arctis_nova_7x::PERCENTAGE,
    arctis_nova_7_gen_2::PROFILE,
    arctis_nova_5::PROFILE,
    arctis_nova_3p::PROFILE,
    arctis_nova_3x::PROFILE,
    arctis_nova_pro_omni::PROFILE,
];
