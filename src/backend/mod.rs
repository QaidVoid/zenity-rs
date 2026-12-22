#[cfg(test)]
pub(crate) mod scripted;
#[cfg(feature = "wayland")]
pub(crate) mod wayland;
#[cfg(feature = "x11")]
pub(crate) mod x11;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use bitflags::bitflags;

#[cfg(not(any(feature = "x11", feature = "wayland")))]
compile_error!("At least one of 'x11' or 'wayland' features must be enabled");

use crate::{error::Error, render::Canvas};

/// Default scale factor for rendering
pub(crate) const DEFAULT_SCALE: f32 = 1.0;

static PARENT_WINDOW: AtomicU32 = AtomicU32::new(0);
static MODAL: AtomicBool = AtomicBool::new(false);

/// Makes dialog windows transient for an X11 window, like zenity's `--attach`.
///
/// The window manager then keeps the dialog above that window. Wayland has no
/// global window IDs, so the Wayland backend ignores it. It is read when each
/// dialog window is created, so set it before showing one.
pub fn set_parent_window(xid: u32) {
    PARENT_WINDOW.store(xid, Ordering::Relaxed);
}

/// Marks dialog windows as modal on X11, like zenity's `--modal`.
///
/// The window manager then keeps the dialog above its parent window, or above
/// the rest of its application when no parent is set. The Wayland backend
/// ignores it. It is read when each dialog window is created, so set it before
/// showing one.
pub fn set_modal(modal: bool) {
    MODAL.store(modal, Ordering::Relaxed);
}

#[cfg(feature = "x11")]
fn parent_window() -> Option<u32> {
    Some(PARENT_WINDOW.load(Ordering::Relaxed)).filter(|&xid| xid != 0)
}

#[cfg(feature = "x11")]
fn modal() -> bool {
    MODAL.load(Ordering::Relaxed)
}

/// Trait for connecting to a display server.
pub(crate) trait DisplayConnection: Sized {
    type Window: Window;

    fn connect() -> Result<Self, Error>;
    fn create_window(&self, width: u16, height: u16) -> Result<Self::Window, Error>;
}

/// Cursor shape types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CursorShape {
    /// Default arrow cursor.
    #[default]
    Default,
    /// Text input (I-beam) cursor.
    Text,
}

/// Trait for interacting with a window.
pub(crate) trait Window {
    fn set_title(&mut self, title: &str) -> Result<(), Error>;
    fn set_contents(&mut self, canvas: &Canvas) -> Result<(), Error>;
    /// Uploads only the given sub-rectangles of `canvas` to the window. Each
    /// rect is `(x, y, w, h)` in canvas (physical) coordinates. An empty slice
    /// is a no-op. Implementations fall back to a full upload via [`Window::set_contents`]
    /// when partial upload is unavailable or a rect covers the whole surface.
    fn set_contents_rects(
        &mut self,
        canvas: &Canvas,
        rects: &[(u32, u32, u32, u32)],
    ) -> Result<(), Error>;
    fn show(&mut self) -> Result<(), Error>;
    fn wait_for_event(&mut self) -> Result<WindowEvent, Error>;
    fn poll_for_event(&mut self) -> Result<Option<WindowEvent>, Error>;
    fn start_drag(&mut self) -> Result<(), Error>;
    fn scale_factor(&self) -> f32;
    fn set_cursor(&mut self, shape: CursorShape) -> Result<(), Error>;
}

/// Events that can be emitted by a window.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) enum WindowEvent {
    CloseRequested,
    RedrawRequested,
    CursorEnter(CursorPos),
    CursorMove(CursorPos),
    CursorLeave,
    ButtonPress(MouseButton, Modifiers),
    ButtonRelease(MouseButton, Modifiers),
    Scroll(ScrollDirection),
    KeyPress(KeyEvent),
    KeyRelease(KeyEvent),
    TextInput(char),
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CursorPos {
    pub x: i16,
    pub y: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MouseButton {
    Left,
    Middle,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub(crate) struct KeyEvent {
    pub keysym: u32,
    pub modifiers: Modifiers,
}

bitflags! {
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub(crate) struct Modifiers: u8 {
        const SHIFT = 0x01;
        const CTRL  = 0x02;
        const ALT   = 0x04;
        const SUPER = 0x08;
    }
}

/// Type-erased window that can be either X11 or Wayland.
pub(crate) enum AnyWindow {
    #[cfg(feature = "x11")]
    X11(Box<x11::X11Window>),
    #[cfg(feature = "wayland")]
    Wayland(Box<wayland::WaylandWindow>),
    #[cfg(test)]
    Scripted(Box<scripted::ScriptedWindow>),
}

impl Window for AnyWindow {
    fn set_title(&mut self, title: &str) -> Result<(), Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.set_title(title),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.set_title(title),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.set_title(title),
        }
    }

    fn set_contents(&mut self, canvas: &Canvas) -> Result<(), Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.set_contents(canvas),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.set_contents(canvas),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.set_contents(canvas),
        }
    }

    fn set_contents_rects(
        &mut self,
        canvas: &Canvas,
        rects: &[(u32, u32, u32, u32)],
    ) -> Result<(), Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.set_contents_rects(canvas, rects),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.set_contents_rects(canvas, rects),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.set_contents_rects(canvas, rects),
        }
    }

    fn show(&mut self) -> Result<(), Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.show(),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.show(),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.show(),
        }
    }

    fn wait_for_event(&mut self) -> Result<WindowEvent, Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.wait_for_event(),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.wait_for_event(),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.wait_for_event(),
        }
    }

    fn poll_for_event(&mut self) -> Result<Option<WindowEvent>, Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.poll_for_event(),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.poll_for_event(),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.poll_for_event(),
        }
    }

    fn start_drag(&mut self) -> Result<(), Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.start_drag(),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.start_drag(),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.start_drag(),
        }
    }

    fn scale_factor(&self) -> f32 {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.scale_factor(),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.scale_factor(),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.scale_factor(),
        }
    }

    fn set_cursor(&mut self, shape: CursorShape) -> Result<(), Error> {
        match self {
            #[cfg(feature = "x11")]
            AnyWindow::X11(w) => w.set_cursor(shape),
            #[cfg(feature = "wayland")]
            AnyWindow::Wayland(w) => w.set_cursor(shape),
            #[cfg(test)]
            AnyWindow::Scripted(w) => w.set_cursor(shape),
        }
    }
}

/// Creates a window using the best available backend.
/// Prefers Wayland, falls back to X11.
pub(crate) fn create_window(width: u16, height: u16) -> Result<AnyWindow, Error> {
    #[cfg(test)]
    if let Some(window) = scripted::take() {
        return Ok(AnyWindow::Scripted(Box::new(window)));
    }
    if cfg!(test) {
        return Err(Error::NoDisplay);
    }

    #[cfg(feature = "wayland")]
    if let Some(window) = try_wayland(width, height) {
        return Ok(window);
    }

    #[cfg(feature = "x11")]
    {
        try_x11(width, height)
    }
    #[cfg(not(feature = "x11"))]
    {
        Err(Error::NoDisplay)
    }
}

/// Connects only when the environment names a compositor. Probing
/// `XDG_RUNTIME_DIR` for sockets would pick up compositors from other sessions
/// of the same user, such as a Wayland session on another VT. An empty value
/// counts as unset, so `WAYLAND_DISPLAY= zenity-rs ...` forces X11.
#[cfg(feature = "wayland")]
fn try_wayland(width: u16, height: u16) -> Option<AnyWindow> {
    let is_set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    if !is_set("WAYLAND_DISPLAY") && !is_set("WAYLAND_SOCKET") {
        return None;
    }

    match wayland::Connection::connect() {
        Ok(conn) => {
            match conn.create_window(width, height) {
                Ok(w) => return Some(AnyWindow::Wayland(Box::new(w))),
                Err(e) => eprintln!("Wayland window creation failed: {e}"),
            }
        }
        Err(e) => eprintln!("Wayland connection failed: {e}"),
    }

    None
}

#[cfg(feature = "x11")]
fn try_x11(width: u16, height: u16) -> Result<AnyWindow, Error> {
    let conn = x11::Connection::connect()?;
    let w = conn.create_window(width, height)?;
    Ok(AnyWindow::X11(Box::new(w)))
}
