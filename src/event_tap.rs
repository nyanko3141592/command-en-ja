use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
use core_graphics::event::{
    CGEvent, CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions,
    CGEventTapPlacement, CGEventType,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::input_source;

// Key codes for left and right Command keys
const LEFT_COMMAND_KEYCODE: i64 = 55;
const RIGHT_COMMAND_KEYCODE: i64 = 54;

// Track modifier state
static LEFT_CMD_DOWN: AtomicBool = AtomicBool::new(false);
static RIGHT_CMD_DOWN: AtomicBool = AtomicBool::new(false);
static OTHER_KEY_PRESSED: AtomicBool = AtomicBool::new(false);
static LAST_FLAGS: AtomicU64 = AtomicU64::new(0);

fn event_callback(
    _proxy: core_graphics::event::CGEventTapProxy,
    event_type: CGEventType,
    event: &CGEvent,
) -> Option<CGEvent> {
    match event_type {
        CGEventType::FlagsChanged => {
            let flags = event.get_flags();
            let keycode = event.get_integer_value_field(core_graphics::event::EventField::KEYBOARD_EVENT_KEYCODE);
            let prev_flags = LAST_FLAGS.swap(flags.bits(), Ordering::SeqCst);
            let prev_flags = CGEventFlags::from_bits_truncate(prev_flags);

            let cmd_was_down = prev_flags.contains(CGEventFlags::CGEventFlagCommand);
            let cmd_is_down = flags.contains(CGEventFlags::CGEventFlagCommand);

            // Detect Command key press
            if !cmd_was_down && cmd_is_down {
                OTHER_KEY_PRESSED.store(false, Ordering::SeqCst);
                if keycode == LEFT_COMMAND_KEYCODE {
                    LEFT_CMD_DOWN.store(true, Ordering::SeqCst);
                } else if keycode == RIGHT_COMMAND_KEYCODE {
                    RIGHT_CMD_DOWN.store(true, Ordering::SeqCst);
                }
            }

            // Detect Command key release
            if cmd_was_down && !cmd_is_down {
                let other_pressed = OTHER_KEY_PRESSED.load(Ordering::SeqCst);

                if LEFT_CMD_DOWN.load(Ordering::SeqCst) && !other_pressed {
                    // Left Command released without other keys -> switch to English
                    input_source::switch_to_ascii();
                }
                if RIGHT_CMD_DOWN.load(Ordering::SeqCst) && !other_pressed {
                    // Right Command released without other keys -> switch to Japanese
                    input_source::switch_to_japanese();
                }

                LEFT_CMD_DOWN.store(false, Ordering::SeqCst);
                RIGHT_CMD_DOWN.store(false, Ordering::SeqCst);
            }
        }
        CGEventType::KeyDown => {
            // Mark that another key was pressed while Command is held
            let flags = event.get_flags();
            if flags.contains(CGEventFlags::CGEventFlagCommand) {
                OTHER_KEY_PRESSED.store(true, Ordering::SeqCst);
            }
        }
        _ => {}
    }

    Some(event.clone())
}

pub fn start_event_tap() -> Result<(), String> {
    let tap = CGEventTap::new(
        CGEventTapLocation::HID,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::ListenOnly,
        vec![CGEventType::FlagsChanged, CGEventType::KeyDown],
        event_callback,
    )
    .map_err(|_| "Failed to create event tap. Check accessibility permissions.")?;

    let loop_source = tap
        .mach_port
        .create_runloop_source(0)
        .map_err(|_| "Failed to create run loop source")?;

    let run_loop = CFRunLoop::get_current();
    run_loop.add_source(&loop_source, unsafe { kCFRunLoopCommonModes });

    tap.enable();

    println!("Event tap started. Press Ctrl+C to exit.");
    CFRunLoop::run_current();

    Ok(())
}
