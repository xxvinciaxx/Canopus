//! Legacy `@aiot/core` extension registration and Application teardown.
//!
//! The legacy host has no Feature descriptor registry. Its per-application
//! extension list supplies the JS owner task. The initializer wraps that
//! application's destruction checkpoint before publishing the primitive.
use super::js::{clear_exception, free, object, Context, Shared};
use super::*;
use crate::{abi, qjs::ring};
use canopus_abi::CanopusContext;
use core::{cell::UnsafeCell, ffi::c_void, mem, ptr, sync::atomic::Ordering};

macro_rules! fw {
    ($address:expr, $ty:ty) => {
        mem::transmute::<usize, $ty>($address | 1)
    };
}

const FRAMEWORK_VTABLE: usize = abi::D_FRAMEWORK_VTABLE;
const APPLICATION_VTABLE: usize = abi::D_APPLICATION_VTABLE;
static APPLICATION_DISPATCH: Shared<[usize; abi::APPLICATION_COPY_WORDS]> =
    Shared(UnsafeCell::new([0; abi::APPLICATION_COPY_WORDS]));

#[repr(C)]
struct ExtensionNode {
    previous: usize,
    next: usize,
    initialize: unsafe extern "C" fn(Context, usize),
    export: unsafe extern "C" fn(Context, usize),
    name: [u8; 32],
}
unsafe impl Sync for ExtensionNode {}

const fn extension_name() -> [u8; 32] {
    let name = b"canopus.astrolink";
    let mut result = [0; 32];
    let mut index = 0;
    while index < name.len() {
        result[index] = name[index];
        index += 1;
    }
    result
}

static EXTENSION: Shared<ExtensionNode> = Shared(UnsafeCell::new(ExtensionNode {
    previous: 0,
    next: 0,
    initialize: initialize_extension,
    export: export_extension,
    name: extension_name(),
}));

static MUTEX_READY: AtomicBool = AtomicBool::new(false);
static INSTALLED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Install the legacy extension and Application-destruction dispatch.
///
/// # Safety
/// Serialized activation publishes only to subsequently launched apps. The
/// extension and vtable copies stay resident until reboot.
pub unsafe fn install(ctx: *const CanopusContext, adapter: &'static Adapter) -> Result<(), i32> {
    if ctx.is_null() {
        return Err(-22);
    }
    if INSTALLED.load(Ordering::Acquire) {
        crate::activation_detail(100);
        return Ok(());
    }
    crate::activation_detail(101);
    // Legacy-host installation only copies read-only Application vtable entries
    // into module RAM and links EXTENSION into the static @aiot/core list
    // sentinel; it never patches Framework or already-running Applications.
    // Allow activation both during early boot (before Framework::getInstance
    // runs) and while a QuickApp such as Canopus Store is open (only newly
    // launched QuickApps run initialize_extension).
    let framework = ptr::read_volatile(abi::D_FRAMEWORK as *const usize);
    let framework_mutex = if framework != 0 {
        if !ring::object(framework, abi::FRAMEWORK_IMPLEMENTATION) {
            return Err(-1101);
        }
        let implementation =
            ptr::read_unaligned((framework + abi::FRAMEWORK_IMPLEMENTATION) as *const usize);
        if !ring::object(implementation, abi::FRAMEWORK_MUTEX + 28) {
            return Err(-1102);
        }
        if ptr::read_volatile(framework as *const usize) != FRAMEWORK_VTABLE {
            return Err(-1103);
        }
        (implementation + abi::FRAMEWORK_MUTEX) as *mut c_void
    } else {
        ptr::null_mut()
    };
    if !MUTEX_READY.load(Ordering::Acquire) {
        let rc = fw!(
            abi::F_UV_MUTEX_INIT,
            unsafe extern "C" fn(*mut c_void) -> i32
        )(MUTEX.0.get().cast());
        if rc != 0 {
            return Err(rc);
        }
        MUTEX_READY.store(true, Ordering::Release);
    }
    let prefix_bytes = abi::VTABLE_PREFIX_WORDS * mem::size_of::<usize>();
    ptr::copy_nonoverlapping(
        (APPLICATION_VTABLE - prefix_bytes) as *const usize,
        APPLICATION_DISPATCH.0.get().cast::<usize>(),
        abi::APPLICATION_COPY_WORDS,
    );
    (*APPLICATION_DISPATCH.0.get())
        [abi::VTABLE_PREFIX_WORDS + abi::LEGACY_APPLICATION_DESTROY_SLOT] =
        destroy_application as *const () as usize;

    crate::activation_detail(102);
    if !framework_mutex.is_null() {
        fw!(abi::F_UV_MUTEX_LOCK, unsafe extern "C" fn(*mut c_void))(framework_mutex);
    }
    crate::activation_detail(103);
    // Serialize the short snapshot and commit even before Framework exists.
    // No firmware call is made in this single-core critical section.
    let installed = crate::runtime::critical(|| {
        let sentinel = abi::LEGACY_EXTENSION_LIST;
        let extension = EXTENSION.0.get() as usize;
        let Some(first) = ring::checked_head(sentinel, extension, |p| {
            ptr::read_volatile(p as *const usize)
        }) else {
            return false;
        };
        (*STATE.0.get()).adapter = Some(adapter);
        (*EXTENSION.0.get()).previous = sentinel;
        (*EXTENSION.0.get()).next = first;
        READY.store(true, Ordering::Release);
        crate::activation_detail(104);
        ptr::write_volatile(first as *mut usize, extension);
        ptr::write_volatile((sentinel as *mut usize).add(1), extension);
        INSTALLED.store(true, Ordering::Release);
        true
    });
    if !framework_mutex.is_null() {
        fw!(abi::F_UV_MUTEX_UNLOCK, unsafe extern "C" fn(*mut c_void))(framework_mutex);
    }
    if !installed {
        return Err(-1105);
    }
    crate::activation_detail(105);
    Ok(())
}

unsafe extern "C" fn destroy_application(application: usize) {
    let runtime =
        ptr::read_unaligned((application + abi::LEGACY_APPLICATION_RUNTIME) as *const usize);
    if ring::object(runtime, abi::LEGACY_RUNTIME_CONTEXT) {
        let context =
            ptr::read_unaligned((runtime + abi::LEGACY_RUNTIME_CONTEXT) as *const Context);
        if ring::object(context as usize, abi::LEGACY_CONTEXT_RUNTIME) {
            on_destroy(context, runtime);
        }
    }
    let original = ptr::read_unaligned(
        (APPLICATION_VTABLE + abi::LEGACY_APPLICATION_DESTROY_SLOT * mem::size_of::<usize>())
            as *const usize,
    );
    fw!(original, unsafe extern "C" fn(usize))(application);
}

unsafe extern "C" fn initialize_extension(context: Context, module: usize) {
    crate::activation_detail(200);
    if !ring::object(context as usize, abi::LEGACY_CONTEXT_RUNTIME) {
        return crate::activation_detail(-1200);
    }
    let runtime =
        ptr::read_unaligned((context as usize + abi::LEGACY_CONTEXT_RUNTIME) as *const usize);
    if !ring::object(runtime, abi::LEGACY_RUNTIME_LOOP + abi::LOOP_WRITE_FD)
        || ptr::read_unaligned((runtime + abi::LEGACY_RUNTIME_CONTEXT) as *const Context) != context
    {
        return crate::activation_detail(-1201);
    }
    if current(context).is_some() {
        return crate::activation_detail(204);
    }
    let application = abi::legacy_application(runtime);
    if !ring::object(application, abi::LEGACY_APPLICATION_RUNTIME) {
        return crate::activation_detail(-1202);
    }
    let dispatch = APPLICATION_DISPATCH
        .0
        .get()
        .cast::<usize>()
        .add(abi::VTABLE_PREFIX_WORDS) as usize;
    let current_dispatch = ptr::read_volatile(application as *const usize);
    if current_dispatch != APPLICATION_VTABLE && current_dispatch != dispatch {
        return crate::activation_detail(-1203);
    }
    // This callback runs on the application's owner task during bootstrap.
    // Install cleanup before any JS object can create native resources.
    ptr::write_volatile(application as *mut usize, dispatch);
    crate::activation_detail(201);
    let loop_pointer = runtime + abi::LEGACY_RUNTIME_LOOP;
    open_owner(context, runtime, loop_pointer);
    crate::activation_detail(202);
    match publish_primitive(context, module) {
        Ok(()) => crate::activation_detail(203),
        Err(detail) => {
            on_destroy(context, runtime);
            if ptr::read_volatile(application as *const usize) == dispatch {
                ptr::write_volatile(application as *mut usize, current_dispatch);
            }
            crate::activation_detail(detail);
        }
    }
}

unsafe extern "C" fn export_extension(context: Context, module: usize) {
    #[cfg(feature = "legacy-btm-gap")]
    if abi::legacy_declare(context, module, c"canopusAstrolink".as_ptr().cast()) < 0 {
        clear_exception(context);
    }
    #[cfg(not(feature = "legacy-btm-gap"))]
    let _ = (context, module);
}

unsafe fn publish_primitive(context: Context, _module: usize) -> Result<(), i32> {
    if current(context).is_none() {
        return Err(-1204);
    }
    let object = object(context);
    if object == super::js::EXCEPTION {
        clear_exception(context);
        return Err(-1205);
    }
    if !expose_owner(context, object) {
        free(context, object);
        return Err(-1206);
    }
    // JS_DefinePropertyValueStr consumes the value even on failure.
    let result = abi::legacy_publish(context, object);
    if result <= 0 {
        if result < 0 {
            clear_exception(context);
        }
        return Err(-1207);
    }
    Ok(())
}
