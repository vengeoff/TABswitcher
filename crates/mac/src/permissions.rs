//! Accessibility (needed to modify and post events) and Input Monitoring (to read keys).

use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::string::{CFString, CFStringRef};

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> u8;
    static kAXTrustedCheckOptionPrompt: CFStringRef;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOHIDCheckAccess(request: u32) -> u32;
    fn IOHIDRequestAccess(request: u32) -> u8;
}

const K_IOHID_REQUEST_TYPE_LISTEN_EVENT: u32 = 1;
const K_IOHID_ACCESS_TYPE_GRANTED: u32 = 0;

fn ax_trusted(prompt: bool) -> bool {
    // SAFETY: framework constant, valid for the process lifetime.
    let key = unsafe { CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt) };
    let opts = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::from(prompt))]);
    // SAFETY: valid options dictionary.
    unsafe { AXIsProcessTrustedWithOptions(opts.as_concrete_TypeRef()) != 0 }
}

pub fn has_accessibility() -> bool {
    ax_trusted(false)
}

/// Shows the system prompt if not yet trusted; returns the current state.
pub fn request_accessibility() -> bool {
    ax_trusted(true)
}

pub fn has_input_monitoring() -> bool {
    // SAFETY: plain query.
    unsafe { IOHIDCheckAccess(K_IOHID_REQUEST_TYPE_LISTEN_EVENT) == K_IOHID_ACCESS_TYPE_GRANTED }
}

/// Shows the system prompt on first use; returns whether access is granted.
pub fn request_input_monitoring() -> bool {
    // SAFETY: plain request.
    unsafe { IOHIDRequestAccess(K_IOHID_REQUEST_TYPE_LISTEN_EVENT) != 0 }
}

#[cfg(test)]
mod tests {
    /// Live system: prints the state for this process (the terminal running the tests).
    #[test]
    #[ignore]
    fn permissions_state() {
        println!(
            "accessibility: {}, input monitoring: {}",
            super::has_accessibility(),
            super::has_input_monitoring()
        );
    }
}
