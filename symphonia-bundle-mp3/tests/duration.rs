// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::io::Cursor;

use symphonia_bundle_mp3::MpaReader;
use symphonia_core::formats::FormatReader;
use symphonia_core::io::MediaSourceStream;

#[test]
fn estimated_duration_never_trims_untagged_vbr_packets() {
    let mut bytes = Vec::new();
    // Start at 128 kbps, then switch to 64 kbps after the estimate window.
    for frame in 0..64 {
        let (rate, size) = if frame < 20 { (0x90, 417) } else { (0x50, 208) };
        bytes.extend([0xff, 0xfb, rate, 0]);
        bytes.resize(bytes.len() + size - 4, 0);
    }
    let stream = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut reader = MpaReader::try_new(stream, Default::default()).unwrap();
    assert!(reader.tracks()[0].duration.unwrap().get() < 64 * 1152);
    let mut n = 0;
    while let Some(packet) = reader.next_packet().unwrap() {
        assert_eq!(packet.trim_end.get(), 0, "packet {n}");
        n += 1;
    }
    assert_eq!(n, 64);
}
