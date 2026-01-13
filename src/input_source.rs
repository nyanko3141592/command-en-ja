use core_foundation::base::TCFType;
use core_foundation::string::CFString;

// Carbon Text Input Source (TIS) API bindings
#[repr(C)]
struct __TISInputSource {
    _data: [u8; 0],
    _marker: core::marker::PhantomData<(*mut u8, core::marker::PhantomPinned)>,
}

type TISInputSourceRef = *mut __TISInputSource;

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn TISCopyCurrentKeyboardInputSource() -> TISInputSourceRef;
    fn TISCopyInputSourceForLanguage(language: core_foundation::string::CFStringRef) -> TISInputSourceRef;
    fn TISSelectInputSource(input_source: TISInputSourceRef) -> i32;
    fn TISGetInputSourceProperty(
        input_source: TISInputSourceRef,
        property_key: core_foundation::string::CFStringRef,
    ) -> *const std::ffi::c_void;
}

// Property key for input source ID
fn k_tis_property_input_source_id() -> CFString {
    CFString::new("TISPropertyInputSourceID")
}

fn get_input_source_id(source: TISInputSourceRef) -> Option<String> {
    if source.is_null() {
        return None;
    }

    unsafe {
        let key = k_tis_property_input_source_id();
        let value_ptr = TISGetInputSourceProperty(source, key.as_concrete_TypeRef());
        if value_ptr.is_null() {
            return None;
        }

        // The returned value is a CFStringRef
        let cf_string_ref = value_ptr as core_foundation::string::CFStringRef;
        let cf_string = CFString::wrap_under_get_rule(cf_string_ref);
        Some(cf_string.to_string())
    }
}

pub fn switch_to_ascii() {
    unsafe {
        let lang = CFString::new("en");
        let source = TISCopyInputSourceForLanguage(lang.as_concrete_TypeRef());
        if !source.is_null() {
            TISSelectInputSource(source);
            core_foundation::base::CFRelease(source as *const std::ffi::c_void);
        }
    }
}

pub fn switch_to_japanese() {
    unsafe {
        let lang = CFString::new("ja");
        let source = TISCopyInputSourceForLanguage(lang.as_concrete_TypeRef());
        if !source.is_null() {
            TISSelectInputSource(source);
            core_foundation::base::CFRelease(source as *const std::ffi::c_void);
        }
    }
}

pub fn get_current_input_source() -> Option<String> {
    unsafe {
        let source = TISCopyCurrentKeyboardInputSource();
        let id = get_input_source_id(source);
        if !source.is_null() {
            core_foundation::base::CFRelease(source as *const std::ffi::c_void);
        }
        id
    }
}
