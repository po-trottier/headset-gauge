//! Synthetic request and response vectors. The live test is in platform/windows.
use super::*;
use crate::devices::profiles;
use std::cell::RefCell;
use std::collections::VecDeque;

#[derive(Default)]
struct Script {
    writes: RefCell<Vec<Vec<u8>>>,
    replies: RefCell<VecDeque<Vec<u8>>>,
    product: Option<String>,
}

impl Script {
    fn reply(&self, bytes: &[u8]) {
        self.replies.borrow_mut().push_back(bytes.to_vec());
    }
    fn next(&self, buf: &mut [u8]) -> Option<usize> {
        let reply = self.replies.borrow_mut().pop_front()?;
        buf[..reply.len()].copy_from_slice(&reply);
        Some(reply.len())
    }
    fn expect(&self, len: usize, prefixes: &[&[u8]]) {
        let writes = self.writes.borrow();
        assert_eq!(prefixes.len(), writes.len());
        for (frame, prefix) in writes.iter().zip(prefixes) {
            assert_eq!(frame.len(), len);
            assert!(
                frame.starts_with(prefix),
                "{frame:?} should start with {prefix:?}"
            );
        }
        assert!(self.replies.borrow().is_empty());
    }
}

impl Io for Script {
    fn write(&self, request: &[u8]) -> Option<()> {
        self.writes.borrow_mut().push(request.to_vec());
        Some(())
    }
    fn read(&self, buf: &mut [u8], ms: i32) -> Option<usize> {
        if ms == 0 {
            return Some(0);
        }
        self.next(buf)
    }
    fn input_report(&self, buf: &mut [u8]) -> Option<()> {
        assert_eq!(buf[0], 7);
        assert_eq!(buf.len(), 62);
        self.next(buf)?;
        Some(())
    }
    fn product(&self) -> Option<String> {
        self.product.clone()
    }
}

#[test]
fn registered_profiles_read_battery_with_the_expected_commands() {
    for profile in profiles() {
        let io = Script::default();
        let p = profile.protocol;
        let Some(snapshot) = p.snapshot else { continue };
        let read = || snapshot(&io).unwrap();
        let mut expected = reading(50, Some(false)).unwrap();
        let result = match profile.id {
            "hyperx.cloud-iii-s" => {
                for (cmd, value) in [(2, 2), (6, 50), (0x48, 0), (4, 1)] {
                    io.reply(&[12, 2, 3, 1, 0, cmd, value]);
                }
                let result = read();
                io.expect(
                    64,
                    &[
                        &[12, 2, 3, 1, 0, 2],
                        &[12, 2, 3, 1, 0, 6],
                        &[12, 2, 3, 1, 0, 0x48],
                        &[12, 2, 3, 1, 0, 4],
                    ],
                );
                expected.muted = Some(true);
                result
            }
            "hyperx.cloud-iii" => {
                io.reply(&[0x66, 0x82, 1, 0, 0]);
                io.reply(&[0x66, 0x8a, 0, 0, 0]);
                io.reply(&[0x66, 0x89, 0, 0, 50]);
                let result = read();
                io.expect(62, &[&[0x66, 0x82], &[0x66, 0x8a], &[0x66, 0x89]]);
                result
            }
            "astro.a50-gen5" | "astro.a50-x" => {
                io.reply(&[2, 12, 6, 0, 6, 12, 50, 0, 0]);
                let result = read();
                io.expect(64, &[&[2, 12, 3, 0, 6, 12]]);
                result
            }
            "audeze.maxwell" | "audeze.maxwell-2" | "turtle_beach.stealth-600-gen3" => {
                assert!(p.get_input_report);
                io.reply(&[7, 10, 0x80, 5, 0x5b, 3, 0, 0xd6, 12, 0, 5, 0x5d, 5]);
                io.reply(&[7, 6, 0x80, 0, 0xd6, 12, 0, 0, 50]);
                let result = read();
                io.expect(62, &[&[6, 7, 0x80, 5, 0x5a, 3, 0, 0xd6, 12, 0]]);
                expected.charging = None;
                result
            }
            "corsair.void-v2" => {
                io.reply(&[1, 1, 2, 0, 0xf4, 1]);
                io.reply(&[1, 1, 2, 0, 2, 0]);
                let result = read();
                io.expect(65, &[&[0, 2, 9, 2, 15], &[0, 2, 9, 2, 16]]);
                result
            }
            "razer.blackshark-v3" | "razer.blackshark-v3-pro" => {
                assert!(p.minimum_seconds >= 300);
                io.reply(&[2, 0, 0x60, 0, 0, 0, 6, 0, 0, 0x80, 0x21, 0, 2, 50, 0]);
                let result = read();
                let frames = io.writes.borrow();
                assert_eq!(frames.len(), 4);
                for (frame, (dir, class)) in
                    frames.iter().zip([(0, 2), (0, 42), (128, 42), (128, 33)])
                {
                    assert_eq!(frame.len(), 64);
                    assert_eq!(&frame[..11], &[2, 0, 96, 0, 0, 0, 4, 0, 0, dir, class]);
                    assert_eq!(frame[62], 0x66 ^ dir ^ class);
                }
                result
            }
            "sony.inzone-h5" | "sony.inzone-h9-ii" => {
                let result = snapshot(&Sony(&io)).unwrap();
                io.expect(64, &[&[2, 12, 1, 0, 252, 8, 150, 195, 65, 4, 1]]);
                result
            }
            "steelseries.nova7" | "steelseries.nova7p" | "steelseries.nova7x" => {
                io.reply(&[0xb0, 0, 2, 3]);
                let result = read();
                io.expect(2, &[&[0, 0xb0]]);
                result
            }
            "steelseries.nova7-fw"
            | "steelseries.nova7p-fw"
            | "steelseries.nova7x-fw"
            | "steelseries.nova7-gen2" => {
                io.reply(&[0xb0, 0, 50, 3]);
                let result = read();
                io.expect(2, &[&[0, 0xb0]]);
                result
            }
            "steelseries.nova3p" | "steelseries.nova3x" | "steelseries.nova5" => {
                io.reply(&[0xb0, 1, 0, 50, 0]);
                let result = read();
                io.expect(2, &[&[0, 0xb0]]);
                result
            }
            "steelseries.nova-pro-omni" => {
                io.reply(&[1, 0xb0, 0, 0, 0, 0, 50, 0, 0, 0, 0, 0, 0, 0, 0, 8]);
                let result = read();
                io.expect(2, &[&[1, 0xb0]]);
                result
            }
            id => panic!("Missing protocol fixture for {id}"),
        };
        assert_eq!(result, expected, "{}", profile.id);
        println!("{} OK", profile.id);
    }
}

struct Sony<'a>(&'a Script);
impl Io for Sony<'_> {
    fn write(&self, r: &[u8]) -> Option<()> {
        let (lo, hi) = (r[11], r[12]);
        assert_eq!(r[13], ((415 + u16::from(lo) + u16::from(hi)) % 256) as u8);
        let mut frame = [2, 14, 4, 255, 10, 0, 150, 195, 20, 4, 16, lo, hi, 0, 50, 0];
        self.0.reply(&frame);
        frame[15] = ((435 + u16::from(lo) + u16::from(hi)) % 256) as u8;
        self.0.reply(&frame);
        self.0.write(r)
    }
    fn read(&self, buf: &mut [u8], ms: i32) -> Option<usize> {
        self.0.read(buf, ms)
    }
}

#[test]
fn offline_invalid_unrelated_and_short_reports_never_invent_a_level() {
    let io = Script::default();
    io.reply(&[0xb0, 0, 4, 0]);
    assert_eq!(steelseries::nova7_steps(&io), Some(Status::default()));
    io.reply(&[0xb0, 0, 5, 3]);
    assert_eq!(steelseries::nova7_steps(&io), None);
    io.reply(&[0xb0, 2, 0, 94, 0]);
    assert_eq!(steelseries::nova5(&io), Some(Status::default()));
    io.reply(&[2, 12, 6, 0, 6, 12, 101, 0, 0]);
    io.reply(&[2, 12, 6, 0, 6]);
    io.reply(&[2, 12, 6, 0, 7, 12, 50, 0, 0]);
    assert_eq!(astro::a50(&io), None);
    io.reply(&[7, 7, 0x80, 5, 0x5b, 3, 0, 0xd6, 12, 0]);
    assert_eq!(airoha::race(&io), None);
    let asleep = Script {
        product: Some("Audeze Maxwell XBOX Dongle".into()),
        ..Default::default()
    };
    assert_eq!(airoha::maxwell(&asleep), Some(Status::default()));
    assert!(asleep.writes.borrow().is_empty());
    io.reply(&[12, 2, 3, 1, 0, 2, 0]);
    assert_eq!(
        hyperx::CLOUD_III_S.snapshot.unwrap()(&io),
        Some(Status::default())
    );
}
