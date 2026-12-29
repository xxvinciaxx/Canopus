//! REDMI Watch 5 eSIM (`miwear.watch.o65m`, firmware `3.110.078`) private target backend.
//!
//! All addresses are verified Thumb callable (`entry | 1`) or data addresses in
//! `vela_ap.bin` (base `0x605C0000`, SHA-256 `5854008a0df5e2d2a04e0dc1187403bcbf56c7b0254d6c5d589cbb311457f400`).

#![allow(non_camel_case_types)]

use core::arch::asm;
use core::ffi::c_void;

macro_rules! call_addr {
    ($addr:expr, $ty:ty $(, $arg:expr)*) => {{
        let f: $ty = unsafe { core::mem::transmute($addr as usize) };
        unsafe { f($($arg),*) }
    }};
}

// Verified firmware Thumb callable / data addresses (o65m 3.110.078)
const FW_NUTTX_OPEN: usize = 0x60b7_5ffd;
const FW_NUTTX_CLOSE: usize = 0x60b7_28b5;
const FW_NUTTX_READ: usize = 0x60b7_66cd;
const FW_NUTTX_WRITE: usize = 0x60b7_7a05;
const FW_NUTTX_LSEEK: usize = 0x60b7_5aa9;
const FW_NUTTX_OPENDIR: usize = 0x605f_5d05;
const FW_NUTTX_READDIR: usize = 0x605f_5d6d;
const FW_NUTTX_CLOSEDIR: usize = 0x605f_5d41;
const FW_NUTTX_ERRNO: usize = 0x605f_5e95;
const FW_NUTTX_CLOCK_GETTIME: usize = 0x605c_0475;
const FW_HEAP_MALLOC: usize = 0x6060_df05;
const FW_HEAP_FREE: usize = 0x6060_dec1;

const FW_PAGE_GOTO: usize = 0x60ea_58cd;
const FW_PAGE_FINISH: usize = 0x60ea_5739;

const FW_LV_OBJ_CREATE: usize = 0x609a_e2b9;
const FW_LV_OBJ_DELETE: usize = 0x609b_6d41;
const FW_LV_OBJ_SET_SIZE: usize = 0x609a_f875;
const FW_LV_OBJ_ALIGN: usize = 0x609a_faad;
const FW_LV_OBJ_ADD_FLAG: usize = 0x609a_e2d9;
const FW_LV_OBJ_CLEAR_FLAG: usize = 0x609a_e385;
const FW_LV_OBJ_REMOVE_STYLE_ALL: usize = 0x609b_50d1;
const FW_LV_OBJ_SET_LOCAL_STYLE_PROP: usize = 0x609b_53b1;
const FW_LV_OBJ_GET_COORDS: usize = 0x609a_fb11;
const FW_LV_OBJ_ADD_EVENT_CB: usize = 0x609a_f391;
const FW_LV_EVENT_GET_CODE: usize = 0x60a5_d931;
const FW_LV_EVENT_GET_USER_DATA: usize = 0x60a5_d955;

const FW_LV_LABEL_CREATE: usize = 0x60aa_3509;
const FW_LV_LABEL_SET_TEXT: usize = 0x60aa_40b5;
const FW_LV_LABEL_SET_LONG_MODE: usize = 0x60aa_41d1;

const FW_LV_IMAGE_CREATE: usize = 0x60aa_214d;
const FW_LV_IMAGE_SET_SRC: usize = 0x60aa_2655;
const FW_LVX_IMAGE_SET_SCALE: usize = 0x60aa_1fc9;

const FW_LV_OBJ_SCROLL_TO_Y: usize = 0x609b_375d;
const FW_LV_OBJ_GET_SCROLL_X: usize = 0x609b_22e1;
const FW_LV_OBJ_GET_SCROLL_Y: usize = 0x609b_22f5;
const FW_LV_OBJ_SET_SCROLLBAR_MODE: usize = 0x609b_21b5;
const FW_LV_OBJ_SET_SCROLL_DIR: usize = 0x609b_21e1;
const FW_LV_OBJ_SET_SCROLL_SNAP_X: usize = 0x609b_2201;

const FW_LVX_STYLE_APPLY: usize = 0x60b4_a5bd;
const FW_LV_TIMER_CREATE: usize = 0x60a6_16f5;
const FW_LV_TIMER_DEL: usize = 0x60a6_1769;

const FW_WL_CREATE: usize = 0x60f0_498d;
const FW_WL_ACQUIRE: usize = 0x60f0_4ae1;
const FW_WL_RELEASE: usize = 0x60f0_4bad;

const FW_MP_OPEN: usize = 0x60d8_f3f1;
const FW_MP_CLOSE: usize = 0x60d8_f451;
const FW_MP_SET_EVENT_CB: usize = 0x60d8_f4ad;
const FW_MP_PREPARE: usize = 0x60d8_f4f9;
const FW_MP_RESET: usize = 0x60d8_f651;
const FW_MP_START: usize = 0x60d8_f77d;
const FW_MP_STOP: usize = 0x60d8_f7a5;
const FW_MP_PAUSE: usize = 0x60d8_f7ed;
const FW_MP_SEEK: usize = 0x60d8_f80d;
const FW_MP_SET_LOOPING: usize = 0x60d8_f841;
const FW_MP_IS_PLAYING: usize = 0x60d8_f875;
const FW_MP_GET_POSITION: usize = 0x60d8_f8a9;
const FW_MP_GET_DURATION: usize = 0x60d8_f8e9;
const FW_MP_SET_VOLUME: usize = 0x60d8_f929;

pub const STYLE_MISANS_REGULAR_24: usize = 0x61ba_54f4;
pub const STYLE_MISANS_MEDIUM_24: usize = 0x61ba_53ec;
pub const STYLE_MISANS_DEMIBOLD_32: usize = 0x61ba_52c0;

pub const O_RDONLY: i32 = 1;
pub const O_WRONLY: i32 = 2;
pub const O_RDWR: i32 = 3;
pub const O_CREAT: i32 = 4;
pub const O_TRUNC: i32 = 0x20;
pub const SEEK_SET: i32 = 0;
pub const SEEK_END: i32 = 2;
pub const DTYPE_DIRECTORY: u8 = 4;

pub type LvxEventCallback = extern "C" fn(*mut c_void);
pub type LvxTimerCallback = extern "C" fn(*mut c_void);
pub type MediaEventCallback = extern "C" fn(*mut c_void, i32, i32, *const u8);

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug, Default)]
pub struct stock_timespec_t {
    pub tv_sec: i64,
    pub tv_nsec: i32,
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct firmware_page_descriptor {
    pub parent_descriptor: *mut c_void, // +0x00
    pub _pad_4: [u8; 0x0c],             // +0x04
    pub page_name: *mut c_void,         // +0x10
    pub page_id: u16,                   // +0x14
    pub app_id: u16,                    // +0x16
    pub flags: u16,                     // +0x18
    pub _pad_1a: [u8; 0x02],            // +0x1a
    pub scheduler_deadline: i32,        // +0x1c
    pub scheduler_priority: i32,        // +0x20
    pub async_destroy_state: u32,       // +0x24
    pub lifecycle_state: u8,            // +0x28
    pub layer: u8,                      // +0x29
    pub page_kind: u8,                  // +0x2a
    pub _pad_2b: [u8; 0x01],            // +0x2b
    pub activity_context: *mut c_void,  // +0x2c
    pub root_object: *mut c_void,       // +0x30
    pub on_signal: *mut c_void,         // +0x34
    pub runtime_default_56: *mut c_void,// +0x38
    pub _pad_3c: [u8; 0x04],            // +0x3c
    pub registry_prev: *mut c_void,     // +0x40
    pub registry_next: *mut c_void,     // +0x44
    pub runtime_parent: *mut c_void,    // +0x48
    pub on_create: *mut c_void,         // +0x4c
    pub on_resume: *mut c_void,         // +0x50
    pub on_foreground_data: *mut c_void,// +0x54
    pub extension_callback_88: *mut c_void, // +0x58
    pub on_pause: *mut c_void,          // +0x5c
    pub on_stop: *mut c_void,           // +0x60
    pub on_ui_destroy: *mut c_void,     // +0x64
    pub extension_callback_104: *mut c_void, // +0x68
    pub extension_callback_108: *mut c_void, // +0x6c
    pub _tail: [u8; 0x08],              // +0x70..0x78 (120 bytes)
}

pub fn canopus_identity_guard() -> i32 {
    0
}

// Heap allocation (o65m kmm_malloc / kmm_free)
pub unsafe fn bt_alloc(size: u32) -> *mut c_void {
    call_addr!(FW_HEAP_MALLOC, unsafe extern "C" fn(u32) -> *mut c_void, size)
}

pub unsafe fn bt_free(allocation: *mut c_void) {
    call_addr!(FW_HEAP_FREE, unsafe extern "C" fn(*mut c_void), allocation)
}

// NuttX VFS & time
pub unsafe fn nuttx_open(path: *const u8, flags: i32) -> i32 {
    call_addr!(
        FW_NUTTX_OPEN,
        unsafe extern "C" fn(*const u8, i32, i32) -> i32,
        path,
        flags,
        0o666
    )
}

pub unsafe fn nuttx_close(fd: i32) -> i32 {
    call_addr!(FW_NUTTX_CLOSE, unsafe extern "C" fn(i32) -> i32, fd)
}

pub unsafe fn nuttx_read(fd: i32, buffer: *mut c_void, count: u32) -> i32 {
    call_addr!(
        FW_NUTTX_READ,
        unsafe extern "C" fn(i32, *mut c_void, u32) -> i32,
        fd,
        buffer,
        count
    )
}

pub unsafe fn nuttx_write(fd: i32, buffer: *const c_void, count: u32) -> i32 {
    call_addr!(
        FW_NUTTX_WRITE,
        unsafe extern "C" fn(i32, *const c_void, u32) -> i32,
        fd,
        buffer,
        count
    )
}

pub unsafe fn nuttx_lseek(fd: i32, offset: i64, whence: i32) -> i64 {
    call_addr!(
        FW_NUTTX_LSEEK,
        unsafe extern "C" fn(i32, i64, i32) -> i64,
        fd,
        offset,
        whence
    )
}

pub unsafe fn nuttx_opendir(path: *const u8) -> *mut c_void {
    call_addr!(
        FW_NUTTX_OPENDIR,
        unsafe extern "C" fn(*const u8) -> *mut c_void,
        path
    )
}

pub unsafe fn nuttx_readdir(dirp: *mut c_void) -> *const u8 {
    call_addr!(
        FW_NUTTX_READDIR,
        unsafe extern "C" fn(*mut c_void) -> *const u8,
        dirp
    )
}

pub unsafe fn nuttx_closedir(dirp: *mut c_void) -> i32 {
    call_addr!(
        FW_NUTTX_CLOSEDIR,
        unsafe extern "C" fn(*mut c_void) -> i32,
        dirp
    )
}

pub unsafe fn get_errno() -> i32 {
    let p = call_addr!(FW_NUTTX_ERRNO, unsafe extern "C" fn() -> *const i32);
    if p.is_null() { 0 } else { unsafe { *p } }
}

pub unsafe fn canopus_fw_clock_gettime(clock: u32, time: *const stock_timespec_t) -> i32 {
    call_addr!(
        FW_NUTTX_CLOCK_GETTIME,
        unsafe extern "C" fn(u32, *const stock_timespec_t) -> i32,
        clock,
        time
    )
}

// Activity navigation
pub unsafe fn activity_navigate(a: u32, b: u32, c: u32, d: u32) -> i32 {
    call_addr!(
        FW_PAGE_GOTO,
        unsafe extern "C" fn(u32, u32, u32, u32) -> i32,
        a,
        b,
        c,
        d
    )
}

pub unsafe fn activity_finish(page: *mut firmware_page_descriptor) -> i32 {
    call_addr!(
        FW_PAGE_FINISH,
        unsafe extern "C" fn(u32),
        page as usize as u32
    );
    0
}

// LVGL v9 objects, labels, images, scrolling, styles, timers
pub unsafe fn lvx_object_create(parent: *mut c_void) -> *mut c_void {
    // o65m lv_obj_create takes 2 arguments: (parent, class_arg = NULL)
    call_addr!(
        FW_LV_OBJ_CREATE,
        unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void,
        parent,
        core::ptr::null()
    )
}

pub unsafe fn lvx_object_delete(object: *mut c_void) {
    call_addr!(FW_LV_OBJ_DELETE, unsafe extern "C" fn(*mut c_void), object)
}

pub unsafe fn lvx_object_set_size(object: *mut c_void, width: i32, height: i32) {
    call_addr!(
        FW_LV_OBJ_SET_SIZE,
        unsafe extern "C" fn(*mut c_void, i32, i32),
        object,
        width,
        height
    )
}

pub unsafe fn lvx_object_align(object: *mut c_void, align: u32, x: i32, y: i32) {
    call_addr!(
        FW_LV_OBJ_ALIGN,
        unsafe extern "C" fn(*mut c_void, u32, i32, i32),
        object,
        align,
        x,
        y
    )
}

pub unsafe fn lvx_object_add_flag(object: *mut c_void, flags: u32) {
    call_addr!(
        FW_LV_OBJ_ADD_FLAG,
        unsafe extern "C" fn(*mut c_void, u32),
        object,
        flags
    )
}

pub unsafe fn lvx_object_clear_flag(object: *mut c_void, flags: u32) {
    call_addr!(
        FW_LV_OBJ_CLEAR_FLAG,
        unsafe extern "C" fn(*mut c_void, u32),
        object,
        flags
    )
}

pub unsafe fn lvx_set_hidden(object: *mut c_void, hidden: u32) {
    const LV_OBJ_FLAG_HIDDEN: u32 = 1;
    if hidden != 0 {
        unsafe { lvx_object_add_flag(object, LV_OBJ_FLAG_HIDDEN) };
    } else {
        unsafe { lvx_object_clear_flag(object, LV_OBJ_FLAG_HIDDEN) };
    }
}

pub unsafe fn lvx_object_remove_style_all(object: *mut c_void) {
    call_addr!(
        FW_LV_OBJ_REMOVE_STYLE_ALL,
        unsafe extern "C" fn(*mut c_void),
        object
    )
}

pub unsafe fn lvx_object_set_local_style_u32(
    object: *mut c_void,
    property: u32,
    value: u32,
    selector: u32,
) {
    call_addr!(
        FW_LV_OBJ_SET_LOCAL_STYLE_PROP,
        unsafe extern "C" fn(*mut c_void, u32, u32, u32),
        object,
        property,
        value,
        selector
    )
}

pub unsafe fn lvx_object_coords(object: *mut c_void) -> [i32; 4] {
    let mut coords = [0i32; 4];
    call_addr!(
        FW_LV_OBJ_GET_COORDS,
        unsafe extern "C" fn(*const c_void, *mut i32),
        object as *const c_void,
        coords.as_mut_ptr()
    );
    coords
}

pub unsafe fn lvx_event_add(
    object: *mut c_void,
    callback: LvxEventCallback,
    event: u32,
    data: *mut c_void,
) {
    let _ = call_addr!(
        FW_LV_OBJ_ADD_EVENT_CB,
        unsafe extern "C" fn(*mut c_void, LvxEventCallback, u32, *mut c_void) -> *mut c_void,
        object,
        callback,
        event,
        data
    );
}

pub unsafe fn lvx_event_get_code(event: *mut c_void) -> u32 {
    call_addr!(
        FW_LV_EVENT_GET_CODE,
        unsafe extern "C" fn(*mut c_void) -> u32,
        event
    )
}

pub unsafe fn lvx_event_get_user_data(event: *mut c_void) -> usize {
    call_addr!(
        FW_LV_EVENT_GET_USER_DATA,
        unsafe extern "C" fn(*mut c_void) -> usize,
        event
    )
}

pub unsafe fn lvx_label_create(parent: *mut c_void) -> *mut c_void {
    call_addr!(
        FW_LV_LABEL_CREATE,
        unsafe extern "C" fn(*mut c_void) -> *mut c_void,
        parent
    )
}

pub unsafe fn lvx_label_set_text(label: *mut c_void, text: *const u8) {
    call_addr!(
        FW_LV_LABEL_SET_TEXT,
        unsafe extern "C" fn(*mut c_void, *const u8),
        label,
        text
    )
}

pub unsafe fn lvx_label_set_long_mode(label: *mut c_void, mode: u32) {
    call_addr!(
        FW_LV_LABEL_SET_LONG_MODE,
        unsafe extern "C" fn(*mut c_void, u32),
        label,
        mode
    )
}

pub unsafe fn lvx_image_create(parent: *mut c_void) -> *mut c_void {
    // o65m lv_image_create takes 2 arguments: (parent, class_arg = NULL)
    call_addr!(
        FW_LV_IMAGE_CREATE,
        unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void,
        parent,
        core::ptr::null()
    )
}

pub unsafe fn lvx_image_set_src(image: *mut c_void, source: *const c_void) {
    call_addr!(
        FW_LV_IMAGE_SET_SRC,
        unsafe extern "C" fn(*mut c_void, *const c_void),
        image,
        source
    )
}

pub unsafe fn lvx_image_set_scale(image: *mut c_void, x: i32, y: i32) {
    call_addr!(
        FW_LVX_IMAGE_SET_SCALE,
        unsafe extern "C" fn(*mut c_void, i32, i32),
        image,
        x,
        y
    )
}

pub unsafe fn lvx_object_scroll_to_y(object: *mut c_void, y: i32, anim: u32) {
    call_addr!(
        FW_LV_OBJ_SCROLL_TO_Y,
        unsafe extern "C" fn(*mut c_void, i32, u32),
        object,
        y,
        anim
    )
}

pub unsafe fn lvx_object_scroll_x(object: *mut c_void) -> i32 {
    call_addr!(
        FW_LV_OBJ_GET_SCROLL_X,
        unsafe extern "C" fn(*mut c_void) -> i32,
        object
    )
}

pub unsafe fn lvx_object_scroll_y(object: *mut c_void) -> i32 {
    call_addr!(
        FW_LV_OBJ_GET_SCROLL_Y,
        unsafe extern "C" fn(*mut c_void) -> i32,
        object
    )
}

pub unsafe fn lvx_object_set_scroll_dir(object: *mut c_void, dir: u32) {
    call_addr!(
        FW_LV_OBJ_SET_SCROLL_DIR,
        unsafe extern "C" fn(*mut c_void, u32),
        object,
        dir
    )
}

pub unsafe fn lvx_object_set_scroll_snap_x(object: *mut c_void, snap: u32) {
    call_addr!(
        FW_LV_OBJ_SET_SCROLL_SNAP_X,
        unsafe extern "C" fn(*mut c_void, u32),
        object,
        snap
    )
}

pub unsafe fn lvx_object_set_scrollbar_mode(object: *mut c_void, mode: u32) {
    call_addr!(
        FW_LV_OBJ_SET_SCROLLBAR_MODE,
        unsafe extern "C" fn(*mut c_void, u32),
        object,
        mode
    )
}

pub unsafe fn lvx_style_apply(object: *mut c_void, style: *const c_void, a: u32, b: u32) -> i32 {
    call_addr!(
        FW_LVX_STYLE_APPLY,
        unsafe extern "C" fn(*mut c_void, *const c_void, u32, u32) -> i32,
        object,
        style,
        a,
        b
    )
}

pub unsafe fn lvx_timer_create(
    callback: LvxTimerCallback,
    period: u32,
    data: *mut c_void,
) -> *mut c_void {
    call_addr!(
        FW_LV_TIMER_CREATE,
        unsafe extern "C" fn(LvxTimerCallback, u32, *mut c_void) -> *mut c_void,
        callback,
        period,
        data
    )
}

pub unsafe fn lvx_timer_delete(timer: *mut c_void) {
    call_addr!(FW_LV_TIMER_DEL, unsafe extern "C" fn(*mut c_void), timer)
}

// Power wakelock
pub unsafe fn o65m_wakelock_create(name: *const u8) -> *mut c_void {
    call_addr!(
        FW_WL_CREATE,
        unsafe extern "C" fn(*const u8) -> *mut c_void,
        name
    )
}

pub unsafe fn o65m_wakelock_acquire(wl: *mut c_void) {
    call_addr!(FW_WL_ACQUIRE, unsafe extern "C" fn(*mut c_void), wl)
}

pub unsafe fn o65m_wakelock_release(wl: *mut c_void) {
    call_addr!(FW_WL_RELEASE, unsafe extern "C" fn(*mut c_void), wl)
}

// Vela mediad synchronous pure-audio player API ("Music")
pub unsafe fn o65m_media_player_open(stream_type: *const u8) -> *mut c_void {
    call_addr!(
        FW_MP_OPEN,
        unsafe extern "C" fn(*const u8) -> *mut c_void,
        stream_type
    )
}

pub unsafe fn o65m_media_player_close(handle: *mut c_void, pending_stop: i32) -> i32 {
    call_addr!(
        FW_MP_CLOSE,
        unsafe extern "C" fn(*mut c_void, i32) -> i32,
        handle,
        pending_stop
    )
}

pub unsafe fn o65m_media_player_set_event_callback(
    handle: *mut c_void,
    cookie: *mut c_void,
    cb: MediaEventCallback,
) -> i32 {
    call_addr!(
        FW_MP_SET_EVENT_CB,
        unsafe extern "C" fn(*mut c_void, *mut c_void, MediaEventCallback) -> i32,
        handle,
        cookie,
        cb
    )
}

pub unsafe fn o65m_media_player_prepare(
    handle: *mut c_void,
    url: *const u8,
    options: *const u8,
) -> i32 {
    call_addr!(
        FW_MP_PREPARE,
        unsafe extern "C" fn(*mut c_void, *const u8, *const u8) -> i32,
        handle,
        url,
        options
    )
}

pub unsafe fn o65m_media_player_reset(handle: *mut c_void) -> i32 {
    call_addr!(
        FW_MP_RESET,
        unsafe extern "C" fn(*mut c_void) -> i32,
        handle
    )
}

pub unsafe fn o65m_media_player_start(handle: *mut c_void) -> i32 {
    call_addr!(
        FW_MP_START,
        unsafe extern "C" fn(*mut c_void) -> i32,
        handle
    )
}

pub unsafe fn o65m_media_player_stop(handle: *mut c_void) -> i32 {
    call_addr!(FW_MP_STOP, unsafe extern "C" fn(*mut c_void) -> i32, handle)
}

pub unsafe fn o65m_media_player_pause(handle: *mut c_void) -> i32 {
    if handle.is_null() {
        return -22;
    }
    call_addr!(
        FW_MP_PAUSE,
        unsafe extern "C" fn(*mut c_void) -> i32,
        handle
    )
}

pub unsafe fn o65m_media_player_seek(handle: *mut c_void, msec: u32) -> i32 {
    call_addr!(
        FW_MP_SEEK,
        unsafe extern "C" fn(*mut c_void, u32) -> i32,
        handle,
        msec
    )
}

pub unsafe fn o65m_media_player_set_looping(handle: *mut c_void, looping: i32) -> i32 {
    call_addr!(
        FW_MP_SET_LOOPING,
        unsafe extern "C" fn(*mut c_void, i32) -> i32,
        handle,
        looping
    )
}

pub unsafe fn o65m_media_player_is_playing(handle: *mut c_void) -> i32 {
    call_addr!(
        FW_MP_IS_PLAYING,
        unsafe extern "C" fn(*mut c_void) -> i32,
        handle
    )
}

pub unsafe fn o65m_media_player_get_position(handle: *mut c_void, out_msec: *mut u32) -> i32 {
    call_addr!(
        FW_MP_GET_POSITION,
        unsafe extern "C" fn(*mut c_void, *mut u32) -> i32,
        handle,
        out_msec
    )
}

pub unsafe fn o65m_media_player_get_duration(handle: *mut c_void, out_msec: *mut u32) -> i32 {
    call_addr!(
        FW_MP_GET_DURATION,
        unsafe extern "C" fn(*mut c_void, *mut u32) -> i32,
        handle,
        out_msec
    )
}

/// Safe soft-float -> hard-float trampoline for `media_player_set_volume(handle, float)`.
/// Loads `f32_bits` into `s0` via raw Thumb-2 encoding of `vmov s0, r1` (`0xee00 0x1a10`).
pub unsafe fn o65m_media_player_set_volume_bits(handle: *mut c_void, f32_bits: u32) -> i32 {
    let mut r0 = handle as usize;
    let mut r1 = f32_bits as usize;
    let mut r2 = FW_MP_SET_VOLUME;
    unsafe {
        asm!(
            ".inst.w 0xee001a10", // vmov s0, r1
            "blx r2",
            inout("r0") r0,
            inout("r1") r1,
            inout("r2") r2,
            out("r3") _,
            out("r12") _,
            out("lr") _,
        );
    }
    r0 as i32
}
