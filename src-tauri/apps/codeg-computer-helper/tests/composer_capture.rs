//! Public helper/app transfer contract after the workspace split.
use codeg_computer_helper::composer_capture::{
    ComposerCaptureCache, ComposerCaptureCollector, ComposerCapturedMonitor,
};
use codeg_protocol::computer::{protocol::ComposerDisplay, types::Rect};

#[test]
fn frozen_capture_round_trips_across_the_public_helper_boundary() {
    let png = vec![42; 1_048_577];
    let monitor = ComposerCapturedMonitor {
        display: ComposerDisplay {
            index: 7,
            display_id: 107,
            name: "Retina".into(),
            bounds: Rect {
                x: -1920.0,
                y: 0.0,
                width: 1920.0,
                height: 1080.0,
            },
            width: 3840,
            height: 2160,
            windows: vec![],
            png_bytes: png.len() as u64,
        },
        png: png.clone(),
    };
    let mut cache = ComposerCaptureCache::new(vec![monitor]).unwrap();
    let mut collector = ComposerCaptureCollector::new(cache.manifest()).unwrap();
    while let Some((index, offset)) = collector.next_request() {
        collector.push(cache.chunk(index, offset).unwrap()).unwrap();
    }
    let captured = collector.finish().unwrap();
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].display.index, 7);
    assert_eq!(captured[0].display.bounds.x, -1920.0);
    assert_eq!(captured[0].png, png);
}
