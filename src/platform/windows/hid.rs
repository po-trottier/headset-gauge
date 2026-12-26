use std::{
    ffi::CStr,
    fs::{File, OpenOptions},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
};
use windows::Win32::{Devices::HumanInterfaceDevice::*, Foundation::HANDLE};

// hidapi's native Windows backend doesn't expose report sizes or GET_INPUT_REPORT.
pub fn lengths(path: &CStr) -> Option<(u16, u16)> {
    let file = OpenOptions::new()
        .access_mode(0)
        .open(path.to_str().ok()?)
        .ok()?;
    let mut data = PHIDP_PREPARSED_DATA::default();
    let mut caps = HIDP_CAPS::default();
    unsafe {
        if HidD_GetPreparsedData(HANDLE(file.as_raw_handle()), &mut data) == 0 {
            return None;
        }
        let result = HidP_GetCaps(data, &mut caps);
        HidD_FreePreparsedData(data);
        result.ok().ok()?;
    }
    Some((caps.InputReportByteLength, caps.OutputReportByteLength))
}

pub fn product(file: &File) -> Option<String> {
    let mut buf = [0u16; 128];
    let ok = unsafe {
        HidD_GetProductString(
            HANDLE(file.as_raw_handle()),
            buf.as_mut_ptr().cast(),
            size_of_val(&buf) as u32,
        )
    };
    (ok != 0).then(|| {
        String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(buf.len())])
    })
}

pub fn get_input(file: &File, report: &mut [u8]) -> Option<()> {
    let ok = unsafe {
        HidD_GetInputReport(
            HANDLE(file.as_raw_handle()),
            report.as_mut_ptr().cast(),
            report.len() as u32,
        )
    };
    (ok != 0).then_some(())
}
