// Only a new mute transition can authorize unmuting. At startup or after a
// reconnect, any existing mute wins.
pub fn sync_target(hardware: bool, inputs: &[bool], previous: Option<bool>) -> bool {
    match previous {
        Some(true) => hardware && inputs.iter().all(|&m| m),
        _ => hardware || inputs.iter().any(|&m| m),
    }
}
