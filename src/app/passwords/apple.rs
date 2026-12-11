// SPDX-License-Identifier: GPL-3.0-only

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2_05::msg_send;
use objc2_05::rc::{Retained, autoreleasepool};
use objc2_05::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation_02::{NSError, NSString};

#[link(name = "LocalAuthentication", kind = "framework")]
unsafe extern "C" {}

/// Prompts for device-owner authentication in a fresh context on every operation.
pub(super) fn authenticate(reason: &str, cancelled: &AtomicBool) -> bool {
    const DEVICE_OWNER_AUTHENTICATION: isize = 2;
    autoreleasepool(|_| {
        let Some(class) = AnyClass::get("LAContext") else {
            return false;
        };
        // SAFETY: LAContext is a system class and +new returns an owned reference.
        let context = unsafe {
            let raw: *mut AnyObject = msg_send![class, new];
            Retained::from_raw(raw)
        };
        let Some(context) = context else {
            return false;
        };
        let reason = NSString::from_str(reason);
        let (sender, receiver) = mpsc::channel();
        let reply = RcBlock::new(move |success: Bool, _: *mut NSError| {
            let _ = sender.send(success.as_bool());
        });
        // SAFETY: The policy is an LAPolicy, reason is an NSString and LAContext retains the reply.
        unsafe {
            let _: () = msg_send![&*context, evaluatePolicy: DEVICE_OWNER_AUTHENTICATION
                localizedReason: &*reason reply: &*reply];
        }
        let start = Instant::now();
        let authenticated = loop {
            if cancelled.load(Ordering::Acquire) || start.elapsed() >= Duration::from_secs(90) {
                break false;
            }
            match receiver.recv_timeout(Duration::from_millis(250)) {
                Ok(answer) => break answer,
                Err(RecvTimeoutError::Disconnected) => break false,
                Err(RecvTimeoutError::Timeout) => {}
            }
        };
        // SAFETY: Invalidating this live context cancels any prompt and prevents its reuse.
        unsafe {
            let _: () = msg_send![&*context, invalidate];
        }
        authenticated && !cancelled.load(Ordering::Acquire)
    })
}
