//! The desktop screenshot commands call this API from outside codeg-acp.
//! Constructing and dropping these futures must not launch the helper or ask
//! for Screen Recording; those operations only happen when they are polled.
#![cfg(all(target_os = "macos", feature = "tauri-runtime"))]

use std::future::Future;

use codeg_acp::computer::backend::BackendError;
use codeg_acp::computer::composer_capture::ComposerCapturedMonitor;
use codeg_acp::computer::local::{capture_composer_screens, request_composer_screen_permission};

fn assert_send_future<T>(_: impl Future<Output = T> + Send) {}

#[test]
fn desktop_can_construct_composer_capture_future() {
    assert_send_future::<Result<Vec<ComposerCapturedMonitor>, BackendError>>(
        capture_composer_screens(Vec::new()),
    );
}

#[test]
fn desktop_can_construct_composer_permission_future() {
    assert_send_future::<Result<(), BackendError>>(request_composer_screen_permission());
}
