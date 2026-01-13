mod event_tap;
mod input_source;

use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::string::CFString;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(
        options: core_foundation::dictionary::CFDictionaryRef,
    ) -> bool;
}

fn check_accessibility_permissions() -> bool {
    unsafe { AXIsProcessTrusted() }
}

fn prompt_accessibility_permissions() {
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let value = CFBoolean::true_value();
    let options = CFDictionary::from_CFType_pairs(&[(key.as_CFType(), value.as_CFType())]);

    unsafe {
        AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef());
    }
}

fn main() {
    println!("CommandEnJa - Command key input source switcher");
    println!("================================================");
    println!("Left Command  -> English (ASCII)");
    println!("Right Command -> Japanese (Kana)");
    println!();

    if !check_accessibility_permissions() {
        println!("Accessibility permissions required.");
        println!("Opening System Preferences...");
        prompt_accessibility_permissions();

        std::thread::sleep(std::time::Duration::from_secs(2));

        if !check_accessibility_permissions() {
            eprintln!("Please grant accessibility permissions and restart the app.");
            eprintln!("System Preferences -> Privacy & Security -> Accessibility");
            std::process::exit(1);
        }
    }

    println!("Accessibility permissions granted.");

    if let Some(current) = input_source::get_current_input_source() {
        println!("Current input source: {}", current);
    }

    println!();
    println!("Starting event tap... Press Ctrl+C to exit.");

    if let Err(e) = event_tap::start_event_tap() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
